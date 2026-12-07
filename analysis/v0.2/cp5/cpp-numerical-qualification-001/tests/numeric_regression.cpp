#include "numeric.hpp"
#include <iostream>
using namespace v7;
int main(){
    unsigned n=0;auto test=[&](bool b){if(!b)throw std::runtime_error("regression");++n;};
    test(ratio(2,6)+ratio(1,6)==R(1,2));test(!(R(1,2)<R(1,2)));test(R(1,8)<=R(1,8));
    test(root(0,4,64)==0);test(root(1,2,700)==1);
    for(unsigned k:{2u,4u}){R r=root(R(2,3),k,64),lo=r-ratio(1,two(64));
        R a=1,b=1;for(unsigned i=0;i<k;i++){a*=r;b*=lo;}test(b<R(2,3)&&a>=R(2,3));}
    bool caught=false;try{two(4097);}catch(const std::overflow_error&){caught=true;}test(caught);
    caught=false;try{root(-1,2,64);}catch(const std::domain_error&){caught=true;}test(caught);
    test(eval(0,0,pred(274943)).terms==eval(0,0,pred(274943)).terms);
    std::cout<<n<<" assertions passed\n";
}
