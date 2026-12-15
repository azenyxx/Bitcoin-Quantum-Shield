#include <gmpxx.h>
#include <optional>
#include <stdexcept>
#include <iostream>
#include <vector>
using R=mpq_class;
using Term=std::optional<R>;
Term union_upper(const std::vector<Term>& events){
    R sum=0;bool missing=false;
    for(const auto& e:events){
        if(!e){missing=true;continue;}
        if(*e<0||*e>1)throw std::domain_error("probability");
        sum+=*e;
    }
    if(missing)return std::nullopt;
    return sum>1?R(1):sum;
}
// a,b are independently supplied nonnegative upper endpoints of square roots.
R hybrid(R outer,R a,R b,mpz_class qp){
    if(outer<0||a<0||b<0||qp<0)throw std::domain_error("negative term");
    R x=a+2*qp*b;return outer+x*x;
}
int main(){
 unsigned n=0;
 auto check=[&](bool ok){++n;if(!ok)throw std::logic_error("check failed");};
 mpz_class Q=mpz_class(1)<<128;
 R u(59865457394299L,mpz_class("100000000000000000000"));u.canonicalize();
 R slack=R(1,2)-u;
 check(u>0&&u<R(6,10000000));check(union_upper({u,slack})==R(1,2));
 check(*union_upper({u,slack/2})<R(1,2));check(!union_upper({u,std::nullopt}));
 check(union_upper({R(3,4),R(3,4)})==1);
 bool caught=false;try{union_upper({R(-1)});}catch(const std::domain_error&){caught=true;}check(caught);
 R a(1,8),b=R(1)/(8*(Q+34));check(hybrid(0,a,b,Q+34)==R(9,64));
 check(hybrid(0,a,2*b,Q+34)>hybrid(0,a,b,Q+34));
 check(hybrid(R(1,8),a,b,Q+34)==R(17,64));
 check(192*Q/Q==192);check(u+slack==R(1,2));
 std::cout<<"{\"tests\":"<<n<<",\"passed\":"<<n<<",\"restricted_residual_strict_ceiling\":\""<<slack<<"\",\"canonical_bound\":null}\n";
}
