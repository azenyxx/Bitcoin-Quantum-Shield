#include "numeric.hpp"
#include <map>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
#include <cmath>
#include <set>
#include <tuple>
using namespace v7;
static double log_display(const R& x){
    if(x==0)return -INFINITY;
    long a,b;double n=mpz_get_d_2exp(&a,x.get_num_mpz_t()),d=mpz_get_d_2exp(&b,x.get_den_mpz_t());
    return (a-b)+std::log2(n/d);
}
int main(int argc,char**argv)try{
    if(argc!=2)throw std::runtime_error("expected historical fixture path");
    std::ifstream file(argv[1]);std::string line;using Key=std::tuple<unsigned,unsigned,unsigned>;
    std::map<Key,R> totals;
    unsigned checks=0;
    auto check=[&](bool ok){if(!ok)throw std::runtime_error("historical predicate failed");++checks;};
    check(274943<=1048576);check(pred(1048576)>=pred(274943));
    check(pred(274943)<=ratio(1,two(369)));check(pred(1048576)<=ratio(1,two(368)));
    R peak=0;Key peak_key;
    std::cout<<"line C t d L_exp historical_le_eighth historical_lt_half limiting comparison exact_V7_upper_bound\n";
    while(std::getline(file,line)){
        std::istringstream in(line);unsigned src,c,t,d,l;std::array<double,7> logs;
        if(!(in>>src>>c>>t>>d>>l))throw std::runtime_error("invalid row");
        if((c!=274943&&c!=1048576)||t>40||t%10||!std::set<unsigned>{0,1,8,16,32}.count(d)||l!=t+d)
            throw std::runtime_error("scenario outside grid");
        for(auto& value:logs){std::string token;in>>token;size_t end;value=std::stod(token,&end);if(end!=token.size())throw std::runtime_error("invalid display");}
        std::string e8,e2,lim,extra; if(!(in>>e8>>e2>>lim)||(in>>extra))throw std::runtime_error("invalid expectations");
        auto row=eval(t,d,pred(c));R total=row.terms.back();Key key{c,t,d};
        if(!totals.emplace(key,total).second)throw std::runtime_error("duplicate row");
        for(unsigned i=0;i<7;i++){
            double v=log_display(row.terms[i]);double tolerance=i<5?0.00500001:0.00050001;
            if(!(v==logs[i]||std::abs(v-logs[i])<=tolerance))throw std::runtime_error("display mismatch line "+std::to_string(src));
        }
        if(e8!=(total<=R(1,8)?"True":"False")||e2!=(total<R(1,2)?"True":"False")||lim!=row.limiting)throw std::runtime_error("expected result mismatch");
        check(total<=R(1,8));if(total>peak){peak=total;peak_key=key;}
        std::cout<<src<<" "<<c<<" "<<t<<" "<<d<<" "<<l<<" "<<e8<<" "<<e2<<" "<<lim<<" MATCH "<<total<<"\n";
    }
    if(totals.size()!=50)throw std::runtime_error("incomplete grid");
    for(unsigned c:{274943u,1048576u}){
        for(unsigned t:{0u,10u,20u,30u,40u}){R prev=-1;for(unsigned d:{0u,1u,8u,16u,32u}){
            R current=totals.at({c,t,d});if(prev>=0)check(current>=prev);prev=current;
        }}
        for(unsigned d:{0u,1u,8u,16u,32u}){bool ok=true;for(unsigned t=10;t<=40;t+=10)ok &= totals.at({c,t,d})>=totals.at({c,t-10,d});check(ok);}
    }
    R baseline=ratio(597624543,two(0)*Z("1000000000000000"));
    check(abs(totals.at({274943,40,32})/baseline-1)<R(1,1000000));
    // Frozen threshold claims: monotone decreasing in s, hence adjacent values certify first acceptance.
    bool thresholds=true;
    for(auto [t,d,s]:{Key{0,0,262},Key{40,0,302},Key{40,32,334}})
        thresholds &= eval(t,d,ratio(1,two(s))).terms.back()<=R(1,8)&&eval(t,d,ratio(1,two(s-1))).terms.back()>R(1,8);
    check(thresholds);check(4*sq(R(two(128)+34))/two(256)>=4);
    const Z scale("100000000000000000000");R scaled=peak*scale;Z floor=scaled.get_num()/scaled.get_den();
    if(checks!=107||peak_key!=Key{1048576,40,32}||peak>=R(6,10000000)||
       abs(peak-ratio(598654574,Z("1000000000000000")))>=ratio(5,Z("10000000000000000")))throw std::runtime_error("maximum certification failed");
    std::cout<<"checks="<<checks<<" rows="<<totals.size()<<" maximum=["<<floor<<","<<floor+1<<"] / "<<scale<<"\n";
    return 0;
}catch(const std::exception& e){std::cerr<<e.what()<<"\n";return 1;}
