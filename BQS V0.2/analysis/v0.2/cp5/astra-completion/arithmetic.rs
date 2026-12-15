// Exact dyadic threshold test for the two documented CP2F entropy rows.
// Rounding a fourth root upward to 64 fractional bits preserves comparison
// with every integral threshold used here.
fn bits(c:u128) -> Option<u32> {
    let factor = |a:u128,b:u128| c.checked_mul(a)?.checked_add(b);
    let x=factor(1,2)?.checked_mul(factor(2,3)?)?.checked_mul(factor(3,4)?)?;
    for k in 0u32..32 {
        if x <= 1u128.checked_shl(4*k)? { return Some(384-k); }
    }
    None
}
fn main(){
    for (c,expected) in [(274943,369),(1<<20,368)] {
        let actual=bits(c);
        println!("C={c} bits={actual:?} expected={expected}");
        if actual!=Some(expected){std::process::exit(1);}
    }
}
