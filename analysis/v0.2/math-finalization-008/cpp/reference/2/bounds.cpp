#include <gmpxx.h>
#include <optional>
#include <stdexcept>
#include <iostream>
using R=mpq_class;
using Limit=std::optional<R>;
Limit combine(Limit a,Limit b){
 if(!a||!b)return {};
 if(*a<0||*a>1||*b<0||*b>1)throw std::domain_error("invalid bound");
 return std::min(*a,*b);
}
int main(){
 int n=0;auto check=[&](bool b){++n;if(!b)throw std::logic_error("test");};
 mpz_class Q=mpz_class(1)<<128;
 R u(mpz_class("59865457394299"),mpz_class("100000000000000000000"));u.canonicalize();
 R slack=R(1,2)-u;mpz_class K=mpz_class(1)<<40;
 R cap=slack/K;
 check(u+K*cap==R(1,2));check(u+K*cap/2<R(1,2));check(u+(K+1)*cap>R(1,2));
 check(!combine({},R(1,3)));check(combine(R(1,4),R(1,3))==R(1,4));
 bool bad=false;try{combine(R(-1),R(0));}catch(const std::domain_error&){bad=true;}check(bad);
 R a(1,8),b=R(1)/(8*(Q+34)),x=2*(Q+34)*b;
 check((a+x)*(a+x)==a*a+2*a*x+x*x);check((a+x)*(a+x)>a*a+x*x);
 check(12*16*Q/Q==192);
 check(29792+64==29856);check(4627+2592==7219);check(29856-7219==22637);
 std::cout<<"{\"checks_passed\":"<<n<<",\"conditional_equal_share_ceiling\":\""<<cap<<"\",\"canonical_margin\":null,\"raw_witness_payload_difference\":22637}\n";
}
