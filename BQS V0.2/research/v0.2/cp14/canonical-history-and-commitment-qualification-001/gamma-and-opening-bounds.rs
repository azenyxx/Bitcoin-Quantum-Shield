// CP14.10 reproducibility: Stirling S(22,j), GA-1 numerics, Lemma Gamma' ITSR scan (f64 log2; exact u128 Stirling).
fn main(){
let k=22usize;let mut s=vec![vec![0u128;k+1];k+1];s[0][0]=1;
for n in 1..=k{for j in 1..=n{s[n][j]=(j as u128)*s[n-1][j]+s[n-1][j-1];}}
let bell:u128=(1..=k).map(|j|s[k][j]).sum();
let p=|e:f64|2f64.powf(e);
let ka=p(128.0)+2.0*p(64.0);let c=(2.0*ka+1.0).powi(2);
let ga=|n:f64|4.0*p(40.0)/p(128.0)+n*n/p(321.0)+8.0*n*c/p(320.0);
let mut o=format!("{{\"bell_22\":{},\"S_22_2\":{},\"GA1_log2_bound_by_N_all\":{{",bell,s[k][2]);
let ns=[("2^40",40.0),("66*2^40",66f64.log2()+40.0),("2^50",50.0),("2^56",56.0),("2^57",57.0),("2^58",58.0),("2^73",73.0)];
for (i,(nm,e)) in ns.iter().enumerate(){if i>0{o+=",";}o+=&format!("\"{}\":{:.4}",nm,ga(p(*e)).log2());}
o+=&format!("}},\"GA1_half_threshold_log2_N_all\":{:.4},",(p(320.0)/(16.0*c)).log2());
let gam=|r:f64|{let mu=r/p(64.0);let mut t=0.0;for j in 1..=k{t+=(s[k][j] as f64)*mu.powi(j as i32);}(t/p(308.0)).min(1.0)};
let itsr=|r:f64|1.5*r*(p(129.0)/p(256.0)).sqrt()+8.0*p(258.0)*gam(r);
o+="\"ITSR_log2_by_log2_r\":{";let mut last=0;
for x in 40..=64{if x>40{o+=",";}let v=itsr(p(x as f64));if v<0.5{last=x;}o+=&format!("\"{}\":{:.4}",x,v.log2());}
o+=&format!("}},\"ITSR_max_log2_r_below_half\":{}}}",last);println!("{}",o);}
