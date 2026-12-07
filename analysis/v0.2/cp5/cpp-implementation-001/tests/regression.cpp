#include "fixtures.hpp"
#include <algorithm>
#include <iostream>
#include <limits>
using namespace fixture;
int main(){
    unsigned total=0,failed=0;
    auto test=[&](const char* name,bool ok){
        ++total;if (!ok) ++failed;std::cout<<name<<" "<<(ok?"PASS":"FAIL")<<"\n";
    };
    auto a=record(4,{3,2,2});a.kind=Stage::Tested;
    std::vector<Record> graph{a,record(3,{1}),record(2,{1}),record(1)};
    auto x=verify(graph);std::reverse(graph.begin(),graph.end());auto y=verify(graph);
    test("deterministic_diamond",x.error.empty()&&y.error.empty()&&x.order==ids({1,2,3,4})&&x.order==y.order&&x.edges==4&&y.edges==4);
    x=verify({a,a});test("duplicate",x.error=="duplicate"&&x.subject==Id{4});
    x=verify({record(2,{3})});test("invalid_ref",x.error=="invalid_ref"&&x.subject==Id{2}&&x.target==Id{3});
    auto r=record(1);r.evidence.reference=" ";x=verify({r});test("missing_evidence",x.error=="missing_evidence"&&x.subject==Id{1});
    r=record(1);r.kind=Stage::Tested;x=verify({r});test("missing_dependency",x.error=="missing_dependency"&&x.subject==Id{1});
    x=verify({record(2,{3}),record(3,{2})});test("cycle",x.error=="cycle"&&x.cycles==std::vector<Nodes>{ids({2,3})}&&x.blocked.empty());
    auto max=std::numeric_limits<std::uint64_t>::max();bool overflow=false;
    try { (void)add(max,1); } catch(const std::overflow_error&) {overflow=true;}
    test("boundaries",overflow&&add(max,0)==max);
    auto e=r.evidence;
    test("promotion",classify(Stage::Analytical,Stage::Qualified,e)==Verdict::Unsupported);
    x=verify({});test("empty",x.error.empty()&&x.order.empty()&&x.edges==0);
    graph={record(1,{2}),record(2,{1}),record(3,{2}),record(4,{4}),record(5,{3,4}),record(6)};
    x=verify(graph);std::reverse(graph.begin(),graph.end());y=verify(graph);
    test("cycle_groups_and_blocked_descendants",x.cycles==std::vector<Nodes>{ids({1,2}),ids({4})}&&x.blocked==ids({3,5})&&x.order==ids({6})&&x.cycles==y.cycles&&x.blocked==y.blocked&&x.order==y.order);
    auto local=[&]{return classify(Stage::Implemented,Stage::Tested,e);};
    auto qual=[&]{return classify(Stage::Tested,Stage::Qualified,e);};
    e.digest="declared";test("unverified_digest",e.present()&&local()==Verdict::Invalid);
    e.integrity_checked=true;e.origin="declared";test("unverified_origin",local()==Verdict::Invalid);
    e.origin_checked=true;test("permitted_local",local()==Verdict::Local);
    test("unsupported_proof",classify(Stage::Tested,Stage::MachineChecked,e)==Verdict::Unsupported);
    e.reviewer="declared";test("review_required",qual()==Verdict::Review);
    e.reviewer_checked=true;e.approval="declared";test("owner_required",qual()==Verdict::Owner);
    e.approval_checked=true;test("synthetic_approved",qual()==Verdict::Local);
    test("invalid_identity_transition",classify(Stage::Tested,Stage::Tested,e)==Verdict::Invalid);
    std::cout<<"executed="<<total<<" passed="<<total-failed<<" failed="<<failed<<" skipped=0\n";return failed?1:0;
}
