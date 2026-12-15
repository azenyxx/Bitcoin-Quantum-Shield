#include <array>
#include <compare>
#include <iostream>
#include <optional>
#include <set>
#include <vector>

struct Key { int id; };
struct Occurrence { int id; };
enum class Op { Generate, UncertainSource, Allocate, Persist, Backup, Restore,
                StaleRestore, Disclose, Approve, Request, Sign, Retire,
                UnknownErasure, WrongDevice, SwitchWriter, Count };
struct Record {
    bool exists{}, retired{}, disclosed{}, unknown{};
    int occurrence{-1}, approvals{}, requests{}, signatures{};
    auto operator<=>(const Record&) const = default;
};
struct State {
    std::array<Record,2> keys{};
    int writer{}, revision{}, durable{-1}, snapshot{-1};
    auto operator<=>(const State&) const = default;
};
std::optional<State> step(State s, Op op, Key key, Occurrence slot, int device) {
    if (device != s.writer || op==Op::WrongDevice) return {};
    auto& k=s.keys.at(key.id);
    int scope=1<<slot.id;
    if(op!=Op::Generate && op!=Op::UncertainSource && !k.exists) return {};
    switch(op) {
    case Op::Generate: case Op::UncertainSource:
        if(k.exists) return {};
        k.exists=true; k.unknown=op==Op::UncertainSource; break;
    case Op::Allocate:
        if(k.unknown || k.disclosed || k.retired || k.occurrence>=0) return {};
        for(const auto& other:s.keys) if(other.occurrence==slot.id) return {};
        k.occurrence=slot.id; break;
    case Op::Persist: s.durable=s.revision; return s;
    case Op::Backup:
        if(s.durable!=s.revision) return {};
        s.snapshot=s.durable; return s;
    case Op::Restore:
        if(s.snapshot<0) return {};
        if(s.snapshot!=s.revision) {k.unknown=true;k.retired=true;break;}
        return s;
    case Op::StaleRestore: k.unknown=true;k.retired=true;break;
    case Op::Disclose: k.disclosed=true;break;
    case Op::Approve: case Op::Request: case Op::Sign:
        if(k.unknown || k.retired || k.occurrence<0) return {};
        if(op==Op::Approve) k.approvals|=scope;
        if(op==Op::Request) {
            if(!(k.approvals & scope)) return {};
            k.requests|=scope;
        }
        if(op==Op::Sign) {
            if(!(k.requests & scope)) return {};
            k.signatures|=scope;
        }
        break;
    case Op::Retire: k.retired=true;break;
    case Op::UnknownErasure: k.unknown=true;break;
    case Op::SwitchWriter: s.writer=1-s.writer;break;
    default:return {};
    }
    ++s.revision;
    return s;
}
bool invariant(const State& a,const State& b) {
    for(unsigned i=0;i<a.keys.size();++i) {
        const auto& x=a.keys[i];const auto& y=b.keys[i];
        if((x.exists&&!y.exists)||(x.unknown&&!y.unknown)||(x.disclosed&&!y.disclosed)
           ||(x.retired&&!y.retired)||(x.occurrence>=0&&x.occurrence!=y.occurrence)
           ||(y.requests & ~y.approvals)||(y.signatures & ~y.requests)) return false;
    }
    return b.keys[0].occurrence<0 || b.keys[0].occurrence!=b.keys[1].occurrence;
}
int main() {
    using enum Op;
    State s;
    int tests=0;
    auto check=[&](Op op,int slot,bool expected,int actor=0){
        auto next=step(s,op,Key{0},Occurrence{slot},actor);
        if(next.has_value()!=expected || (next&&!invariant(s,*next))) std::exit(2);
        if(next) s=*next;
        ++tests;
    };
    check(Generate,0,true);check(Allocate,0,true);check(Allocate,1,false);
    check(Persist,0,true);check(Backup,0,true);check(Restore,0,true);
    check(Approve,0,true);check(Request,1,false);check(Request,0,true);
    check(Sign,1,false);check(Sign,0,true);check(Disclose,0,true);
    check(SwitchWriter,0,true);check(Sign,0,false);check(Restore,0,true,1);
    if(!s.keys[0].retired || !s.keys[0].disclosed || !s.keys[0].unknown) return 3;
    s={};check(UncertainSource,0,true);check(Allocate,0,false);
    s={};check(Generate,0,true);check(UnknownErasure,0,true);check(Allocate,0,false);
    std::set<State> seen{State{}};std::vector<State> layer{State{}};
    long candidates=0,accepted=0;
    for(int depth=0;depth<4;++depth){
        std::vector<State> fresh;
        for(const auto& from:layer) for(int op=0;op<int(Count);++op)
        for(int key=0;key<2;++key) for(int slot=0;slot<2;++slot) for(int device=0;device<2;++device){
            ++candidates;auto next=step(from,Op(op),Key{key},Occurrence{slot},device);
            if(!next) continue;
            ++accepted;if(!invariant(from,*next)) return 4;
            if(seen.insert(*next).second) fresh.push_back(*next);
        }
        layer=std::move(fresh);
    }
    std::cout<<"{\"states\":"<<seen.size()<<",\"evaluated\":"<<candidates
             <<",\"accepted_edge_checks\":"<<accepted<<",\"violations\":0,\"depth\":4,\"passed_vectors\":"<<tests<<"}\n";
}
