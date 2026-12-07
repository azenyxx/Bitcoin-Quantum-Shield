#include "evidence.hpp"
#include <algorithm>
#include <limits>
#include <map>
#include <set>
#include <stdexcept>
namespace cp5 {
static bool filled(const std::string& s) { return s.find_first_not_of(" \t\n\r\f\v")!=std::string::npos; }
bool Evidence::present() const { return filled(reference); }
std::uint64_t add(std::uint64_t a,std::uint64_t b) {
    if (b>std::numeric_limits<std::uint64_t>::max()-a) throw std::overflow_error("counter");
    return a+b;
}
Verdict classify(Stage from, Stage to, const Evidence& e) {
    if (!e.present() || from==to) return Verdict::Invalid;
    enum class Gate { Local, Reviewed };
    static const std::map<std::pair<Stage,Stage>,Gate> table{
        {{Stage::Implemented,Stage::Tested},Gate::Local},
        {{Stage::Tested,Stage::Qualified},Gate::Reviewed}};
    auto row=table.find({from,to});
    if (row==table.end()) return Verdict::Unsupported;
    if (!filled(e.digest)||!e.integrity_checked||!filled(e.origin)||!e.origin_checked)
        return Verdict::Invalid;
    if (row->second==Gate::Reviewed) {
        if (!filled(e.reviewer)||!e.reviewer_checked) return Verdict::Review;
        if (!filled(e.approval)||!e.approval_checked) return Verdict::Owner;
    }
    return Verdict::Local;
}
Result verify(const std::vector<Record>& records) {
    Result out;
    std::map<Id,const Record*> nodes;
    std::set<Id> duplicates, ready;
    for (const auto& r:records)
        if (!nodes.emplace(r.id,&r).second) duplicates.insert(r.id);
    auto fail=[&](std::string reason,Id id){
        out.error=reason; out.subject=id; return out;
    };
    if (!duplicates.empty()) return fail("duplicate",*duplicates.begin());
    std::map<Id,Nodes> parents,children;
    std::map<Id,std::uint64_t> degree;
    for (const auto& [id,r]:nodes) {
        if (!r->evidence.present()) return fail("missing_evidence",id);
        std::set<Id> deps(r->deps.begin(),r->deps.end());
        if (deps.empty() && r->kind==Stage::Tested) return fail("missing_dependency",id);
        for (Id dep:deps) {
            if (!nodes.count(dep)) {out.target=dep;return fail("invalid_ref",id);}
            parents[id].push_back(dep); children[dep].push_back(id);
        }
        degree[id]=deps.size(); out.edges=add(out.edges,deps.size());
        if (deps.empty()) ready.insert(id);
    }
    while (!ready.empty()) {
        Id id=*ready.begin(); ready.erase(ready.begin()); out.order.push_back(id);
        for (Id child:children[id]) if (--degree.at(child)==0) ready.insert(child);
    }
    if (out.order.size()==nodes.size()) return out;
    out.error="cycle";
    Nodes finish;
    std::set<Id> seen;
    for (auto [root,n]:degree) {
        if (!n || seen.count(root)) continue;
        std::vector<std::pair<Id,bool>> stack{{root,false}};
        while (!stack.empty()) {
            auto [id,exit]=stack.back();stack.pop_back();
            if (exit) {finish.push_back(id);continue;}
            if (!seen.insert(id).second) continue;
            stack.emplace_back(id,true);
            for (Id p:parents[id]) if (degree.at(p)) stack.emplace_back(p,false);
        }
    }
    seen.clear(); std::reverse(finish.begin(),finish.end());
    for (Id root:finish) {
        if (!seen.insert(root).second) continue;
        Nodes group,stack{root};
        while (!stack.empty()) {
            Id id=stack.back(); stack.pop_back();group.push_back(id);
            for (Id c:children[id]) if (degree.at(c)&&seen.insert(c).second) stack.push_back(c);
        }
        if (group.size()>1 || std::binary_search(parents[root].begin(),parents[root].end(),root)) {
            std::sort(group.begin(),group.end());out.cycles.push_back(group);
        } else out.blocked.push_back(root);
    }
    std::sort(out.cycles.begin(),out.cycles.end());std::sort(out.blocked.begin(),out.blocked.end());
    return out;
}
}
