//! Reader for BQS-C2-VEC/1 (docs/FIXTURE-FORMAT.md) and cross-language conformance classification.
use crate::Reject;
use crate::big::Rank;
use crate::codec::{Codec, Digits};
use crate::frame::{Coin, Context};
use crate::hash::{Role, h};
use crate::size;
use crate::verify::{intermediates, verify};
use crate::witness::{self, ITEM_LEN, WITNESS_LEN};

/// Format identifier on line 1.
pub const FORMAT: &str = "format BQS-C2-VEC/1";
/// Convention set on line 2.
pub const CONVENTIONS: &str = "conventions C2-EXP-1";

/// One record: ordered `key value` fields and the line where it starts.
#[derive(Debug, Clone)]
pub struct Record {
    pub line: usize,
    pub fields: Vec<(String, String)>,
}

impl Record {
    fn err(&self, msg: &str) -> Reject {
        Reject::Fixture {
            line: self.line,
            msg: msg.to_string(),
        }
    }

    /// First value of `key`.
    pub fn get(&self, key: &str) -> Result<&str, Reject> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .ok_or_else(|| self.err(&format!("missing {key}")))
    }

    fn hex(&self, key: &str) -> Result<Vec<u8>, Reject> {
        decode_hex(self.get(key)?).ok_or_else(|| self.err(&format!("bad hex in {key}")))
    }

    fn dec(&self, key: &str) -> Result<u64, Reject> {
        decimal(self.get(key)?).ok_or_else(|| self.err(&format!("bad decimal in {key}")))
    }
}

/// Lowercase, even-length hex without prefix.
pub fn decode_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    s.as_bytes()
        .chunks(2)
        .map(|p| Some((nibble(p[0])? << 4) | nibble(p[1])?))
        .collect()
}

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

/// Lowercase hex encoding.
pub fn encode_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Unsigned decimal without sign or leading zeros.
pub fn decimal(s: &str) -> Option<u64> {
    let ok =
        !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if ok { s.parse().ok() } else { None }
}

/// Parses a whole file under the whitespace convention (SUP-RU-01): ASCII, header on lines 1-2,
/// LF only, final LF, no blank lines, no repeated non-`coin` keys, non-empty key and value.
pub fn read(text: &str) -> Result<Vec<Record>, Reject> {
    let bad = |line: usize, msg: &str| Reject::Fixture {
        line,
        msg: msg.to_string(),
    };
    if !text.is_ascii() || text.contains('\r') {
        return Err(bad(0, "non-ASCII or CR"));
    }
    let body = text
        .strip_suffix('\n')
        .ok_or_else(|| bad(0, "missing final LF"))?;
    let mut lines = body.split('\n').enumerate().map(|(i, l)| (i + 1, l));
    if lines.next().map(|(_, l)| l) != Some(FORMAT) {
        return Err(bad(1, "format line"));
    }
    if lines.next().map(|(_, l)| l) != Some(CONVENTIONS) {
        return Err(bad(2, "conventions line"));
    }
    let mut recs = Vec::new();
    let mut cur: Option<Record> = None;
    for (n, line) in lines {
        if line.starts_with('#') {
            continue;
        }
        if line == "end" {
            recs.push(cur.take().ok_or_else(|| bad(n, "end without record"))?);
            continue;
        }
        let (k, v) = line
            .split_once(' ')
            .ok_or_else(|| bad(n, "expected key value"))?;
        if k.is_empty() || v.is_empty() {
            return Err(bad(n, "empty key or value"));
        }
        let rec = cur.get_or_insert_with(|| Record {
            line: n,
            fields: Vec::new(),
        });
        if k != "coin" && rec.fields.iter().any(|(a, _)| a == k) {
            return Err(bad(n, "repeated key"));
        }
        rec.fields.push((k.to_string(), v.to_string()));
    }
    if cur.is_some() {
        return Err(bad(0, "unterminated record"));
    }
    Ok(recs)
}

/// Outcome of one record. There is no partial outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
}

/// Result for one record.
#[derive(Debug, Clone)]
pub struct Verdict {
    pub kind: String,
    pub id: String,
    pub outcome: Outcome,
    pub note: String,
}

/// Context fields of a record.
pub fn context_of(r: &Record) -> Result<Context, Reject> {
    let genesis: [u8; 32] = r
        .hex("genesis")?
        .try_into()
        .map_err(|_| r.err("genesis width"))?;
    let index = u32::try_from(r.dec("index")?).map_err(|_| r.err("index"))?;
    let mut coins = Vec::new();
    for (k, v) in &r.fields {
        if k == "coin" {
            let (a, s) = v.split_once(' ').ok_or_else(|| r.err("coin"))?;
            let amount = decimal(a).ok_or_else(|| r.err("coin amount"))?;
            coins.push(Coin {
                amount,
                script: decode_hex(s).ok_or_else(|| r.err("coin script"))?,
            });
        }
    }
    Ok(Context {
        genesis,
        stripped: r.hex("stripped")?,
        index,
        coins,
    })
}

/// Evaluates all records.
pub fn evaluate(recs: &[Record]) -> Vec<Verdict> {
    let codec = Codec::global();
    recs.iter()
        .map(|r| {
            let kind = r.get("kind").unwrap_or("?").to_string();
            let id = r.get("id").unwrap_or("?").to_string();
            let (outcome, note) =
                classify(codec, r, &kind).unwrap_or_else(|e| (Outcome::Fail, e.to_string()));
            Verdict {
                kind,
                id,
                outcome,
                note,
            }
        })
        .collect()
}

fn pass_if(ok: bool, what: &str) -> (Outcome, String) {
    (
        if ok { Outcome::Pass } else { Outcome::Fail },
        what.to_string(),
    )
}

fn digit_string(x: &Digits) -> String {
    x.iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Independent literal oracle for C2-EXP-1 §5 framing.
fn structurally_valid(w: &[u8]) -> bool {
    w.len() == 3069 && w[..5] == [0x01, 0xfd, 0xf9, 0x0b, 0xc2]
}

fn classify(codec: &Codec, r: &Record, kind: &str) -> Result<(Outcome, String), Reject> {
    Ok(match kind {
        "count" => pass_if(
            r.hex("value")? == codec.domain_size().to_be_bytes(65)?,
            "|D| equals 65-byte value",
        ),
        "rank" => {
            let rb = r.hex("rank")?;
            if rb.len() != 65 {
                return Err(r.err("rank width"));
            }
            let x = codec.unrank(&Rank::from_be_bytes(&rb)?)?;
            let ok = digit_string(&x) == r.get("digits")? && codec.rank(&x)?.to_be_bytes(65)? == rb;
            pass_if(ok, "unrank(rank) = digits and rank(digits) = rank")
        }
        "rank-reject" => match codec.unrank(&Rank::from_be_bytes(&r.hex("rank")?)?) {
            Err(Reject::RankRange) => (Outcome::Pass, "rejected: RankRange".to_string()),
            other => (Outcome::Fail, format!("expected RankRange, got {other:?}")),
        },
        "size" => {
            let z = size::single_input(r.dec("stripped")?)?;
            let ok = r.dec("item")? == ITEM_LEN as u64
                && r.dec("witness")? == WITNESS_LEN as u64
                && r.dec("tx")? == z.tx
                && r.dec("wu")? == z.wu
                && r.dec("vb")? == z.vb;
            pass_if(ok, "reference accounting")
        }
        "hash" => {
            let role = r.hex("role")?;
            let [b] = role[..] else {
                return Err(r.err("role width"));
            };
            let role = Role::from_byte(b).ok_or_else(|| r.err("unknown role"))?;
            pass_if(
                encode_hex(&h(role, &r.hex("args")?)) == r.get("out")?,
                "H_role(args) byte-exact",
            )
        }
        "witness" => {
            let c = context_of(r)?;
            let w = r.hex("witness")?;
            verify(codec, &c, &w)?;
            let i = intermediates(codec, &c, &w)?;
            let o = witness::parse(&w)?;
            let checks = [
                ("round-trip", witness::serialize(&o)[..] == w[..]),
                ("framing", structurally_valid(&w)),
                ("item_len", r.dec("item_len")? == ITEM_LEN as u64),
                ("witness_len", r.dec("witness_len")? == WITNESS_LEN as u64),
                ("frame", r.get("frame")? == encode_hex(&i.frame)),
                ("mstar", r.get("mstar")? == encode_hex(&i.mstar)),
                ("digits", r.get("digits")? == digit_string(&i.digits)),
                ("top", r.get("top")? == encode_hex(&i.top)),
                ("leaf", r.get("leaf")? == encode_hex(&i.leaf)),
                ("root", r.get("root")? == encode_hex(&i.root)),
                ("program", r.get("program")? == encode_hex(&i.program)),
            ];
            match checks.iter().find(|(_, ok)| !ok) {
                None => (Outcome::Pass, "verify accepts; 7 public intermediates byte-exact; lengths; serialize(parse(w)) = w".to_string()),
                Some((name, _)) => (Outcome::Fail, format!("mismatch: {name}")),
            }
        }
        "witness-reject" => {
            let c = context_of(r)?;
            let w = r.hex("witness")?;
            let parser_agrees = witness::parse(&w).is_ok() == structurally_valid(&w);
            match verify(codec, &c, &w) {
                Err(e) if parser_agrees => (Outcome::Pass, format!("rejected: {e}")),
                Err(e) => (
                    Outcome::Fail,
                    format!("rejected ({e}) but parser disagrees with framing oracle"),
                ),
                Ok(()) => (Outcome::Fail, "accepted a rejection vector".to_string()),
            }
        }
        _ => (Outcome::Fail, "unknown kind".to_string()),
    })
}
