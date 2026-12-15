#include <gmpxx.h>
#include <iostream>
#include <vector>
#include <set>
#include <stdexcept>
#include <string>
struct Generation { unsigned id; };
struct Occurrence { unsigned id; };
struct Entry {
    unsigned generation, occurrence, seed;
    bool operator==(const Entry&) const = default;
};
enum class Result { admitted, exhausted, unknown, conflict, invalid };
class Registry {
    unsigned space, cap;
    std::vector<Entry> history;
public:
    Registry(unsigned n,unsigned a):space(n),cap(a) {
        if (!n || !a) throw std::invalid_argument("empty space or retry cap");
    }
    auto snapshot() const { return history; }
    bool restore(const std::vector<Entry>& saved) const { return saved==history; }
    Result admit(Generation g,Occurrence o,bool provenance,const std::vector<unsigned>& tape) {
        if (!provenance) return Result::unknown;
        if (tape.size()!=cap) return Result::invalid;
        for(auto x:tape) if(x>=space) return Result::invalid;
        std::set<unsigned> used;
        for(const auto& e:history) {
            if(e.generation==g.id || e.occurrence==o.id) return Result::conflict;
            used.insert(e.seed);
        }
        for(auto x:tape) if(!used.contains(x)) {
            history.push_back({g.id,o.id,x});
            return Result::admitted;
        }
        return Result::exhausted;
    }
};
mpq_class completion(unsigned n,unsigned k,unsigned cap) {
    if(!n || !cap || k>n) throw std::invalid_argument("domain");
    mpq_class total=1;
    for(unsigned j=0;j<k;++j) {
        mpq_class miss=1;
        for(unsigned a=0;a<cap;++a) miss*=mpq_class(j,n);
        total*=1-miss;
    }
    total.canonicalize();
    return total;
}
int main() {
    using enum Result;
    Registry r(4,2);int passed=0;
    auto check=[&](bool condition){if(!condition) throw std::runtime_error("vector failed");++passed;};
    check(r.admit({0},{0},false,{0,1})==unknown);
    check(r.admit({0},{0},true,{0,1})==admitted);
    auto saved=r.snapshot();
    check(r.admit({1},{1},true,{0,0})==exhausted && r.restore(saved));
    check(r.admit({1},{1},true,{0,2})==admitted);
    check(!r.restore(saved) && r.restore(r.snapshot()));
    check(r.admit({2},{1},true,{1,3})==conflict);
    check(r.admit({1},{2},true,{1,3})==conflict);
    check(r.admit({2},{2},true,{4,0})==invalid);
    check(r.admit({2},{2},true,{1})==invalid);
    check(completion(4,0,2)==1 && completion(1,1,1)==1);
    try { (void)completion(2,3,1);check(false); } catch(const std::invalid_argument&) {check(true);}
    unsigned completed=0;
    for(unsigned bits=0;bits<4096;++bits) {
        Registry test(4,2); unsigned tape=bits; bool ok=true;
        for(unsigned j=0;j<3 && ok;++j) {
            ok=test.admit({j},{j},true,{tape%4,(tape/4)%4})==admitted;
            tape/=16;
        }
        completed+=ok;
    }
    mpq_class observed(completed,4096);observed.canonicalize();
    check(observed==completion(4,3,2));
    std::cout<<"{\"passed\":"<<passed<<",\"tapes\":4096,\"complete\":"<<completed
             <<",\"completion_probability\":\""<<observed<<"\"}\n";
}
