#pragma once
#include <gmpxx.h>
#include <array>
#include <stdexcept>
namespace v7 {
using Z=mpz_class;
using R=mpq_class;
inline Z two(unsigned n){if(n>4096)throw std::overflow_error("exponent outside verifier domain");return Z(1)<<n;}
inline R ratio(Z n,Z d){if(d<=0)throw std::domain_error("denominator");R r(n,d);r.canonicalize();return r;}
inline R sq(const R& a){return a*a;}
inline R root(const R& x,unsigned degree,unsigned bits){
    if(x<0 || (degree!=2&&degree!=4) || bits>700)throw std::domain_error("root domain");
    Z scaled=x.get_num()*two(degree*bits);
    Z whole=scaled/x.get_den(), r;
    mpz_root(r.get_mpz_t(),whole.get_mpz_t(),degree);
    Z power;mpz_pow_ui(power.get_mpz_t(),r.get_mpz_t(),degree);
    if(power*x.get_den()<scaled)++r;
    return ratio(r,two(bits));
}
inline R pred(unsigned c){
    Z z=c;return root(R((z+2)*(2*z+3)*(3*z+4)),4,64)/two(384);
}
struct Row { std::array<R,7> terms; const char* limiting; };
inline Row eval(unsigned t,unsigned d,const R& p){
    const Z T=two(t), L=T*two(d), B=L-T,N=L+B,Q=two(128)+34,M=two(320);
    R domain=L*(ratio(1,two(128))+ratio(1,two(136))+ratio(1,two(144)));
    R duplicate=ratio(L*(L-1),two(257)), collision=ratio(N*(N-1),2*M);
    R ref=T*sq((Q*root(10,2,700)+1)/two(160));
    R pi=L*p+ratio(2*B,M*M);
    R hybrid=sq(root(ref,2,700)+2*Q*root(pi,2,700));
    std::array<R,4> candidates{domain,duplicate,collision,hybrid};
    unsigned best=0;for(unsigned i=1;i<4;i++)if(candidates[i]>candidates[best])best=i;
    const char* labels[]={"eps_domain","eps_duplicate","eps_collision",ref>=4*Q*Q*pi?"hybrid(eps_ref)":"hybrid(4Q'^2 pi_avg)"};
    return {{domain,duplicate,collision,ref,pi,hybrid,domain+duplicate+collision+hybrid},labels[best]};
}
}
