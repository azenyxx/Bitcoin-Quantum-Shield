#include <gmpxx.h>
#include <iostream>
int main(){
    const mpz_class Q=mpz_class(1)<<128;
    const mpz_class coefficient=12*16;
    const mpq_class term=mpq_class(coefficient)*Q/Q;
    // Largest integer argument satisfying the strict single-term threshold.
    const mpz_class half=(Q-1)/(2*coefficient), eighth=(Q-1)/(8*coefficient);
    const mpz_class scale("100000000000000000000");
    const mpq_class lo(mpz_class("59865457394298"),scale), hi(mpz_class("59865457394299"),scale);
    bool ok=term==192 && 2*coefficient*half<Q && 2*coefficient*(half+1)>=Q
        && 8*coefficient*eighth<Q && 8*coefficient*(eighth+1)>=Q
        && lo<=hi && hi<mpq_class(6,10000000) && mpq_class(6,10000000)<mpq_class(1,2);
    std::cout<<"{\"B_UD_at_formal_argument\":"<<term<<",\"strict_half_last_q\":\""<<half
        <<"\",\"strict_eighth_last_q\":\""<<eighth<<"\",\"checks_pass\":"<<(ok?"true":"false")<<"}\n";
    return ok?0:1;
}
