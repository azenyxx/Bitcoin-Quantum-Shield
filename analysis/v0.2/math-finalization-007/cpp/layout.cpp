#include <array>
#include <cstddef>
#include <iostream>
#include <optional>
#include <vector>
enum class Gate { Prf, F, H, T };
struct Layout { std::size_t offset, fields; unsigned type; };
Layout layout(Gate g) {
    switch(g) {
    case Gate::Prf: return {86,1,5};
    case Gate::F: return {86,1,0};
    case Gate::H: return {150,2,2};
    case Gate::T: return {150,67,1};
    }
    throw "invalid gate";
}
using Bytes=std::vector<unsigned char>;
using Word=std::array<unsigned char,32>;
std::optional<Word> field(Gate g,const Bytes& msg,std::size_t index) {
    auto l=layout(g);
    if(msg.size()!=l.offset+32*l.fields || index>=l.fields) return {};
    if(msg[l.offset-22+9]!=l.type) return {};
    for(std::size_t i=32;i<l.offset-22;++i) if(msg[i]!=0) return {};
    Word word{};
    for(std::size_t j=0;j<word.size();++j) word[j]=msg[l.offset+32*index+j];
    return word;
}
int main() {
    int checks=0;
    auto test=[&](bool ok){if(!ok) throw "failed";++checks;};
    for(auto g:{Gate::Prf,Gate::F,Gate::H,Gate::T}){
        auto l=layout(g);Bytes msg(l.offset+32*l.fields);
        msg[l.offset-22+9]=l.type;
        for(std::size_t i=0;i<l.fields;++i){
            Word expected{};
            for(unsigned j=0;j<32;++j) msg[l.offset+32*i+j]=expected[j]=static_cast<unsigned char>(i+j);
            test(field(g,msg,i)==expected);
        }
        test(!field(g,msg,l.fields));
        msg[32]=1;test(!field(g,msg,0));msg[32]=0;
        msg[l.offset-22+9]^=1;test(!field(g,msg,0));
        msg[l.offset-22+9]^=1;msg.pop_back();test(!field(g,msg,0));
    }
    std::cout<<"layout assertions passed: "<<checks<<"\n";
}
