#pragma once
#include "evidence.hpp"
namespace fixture {
using namespace cp5;
inline Nodes ids(std::initializer_list<unsigned> values) {
    Nodes out; for (auto n:values) out.push_back(Id{n}); return out;
}
inline Record record(unsigned n,std::initializer_list<unsigned> deps={}) {
    Evidence e; e.reference="fixture"; return {Id{n},Stage::Implemented,e,ids(deps)};
}
}
