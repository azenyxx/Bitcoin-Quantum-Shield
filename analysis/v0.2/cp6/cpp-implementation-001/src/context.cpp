#include "context.hpp"
#include <utility>
namespace cp6 {
std::uint16_t narrow(std::size_t n){
    if(n>65535)throw Invalid("u16 overflow");
    return static_cast<std::uint16_t>(n);
}
Context::Context(ContextId id,Mode mode,std::size_t count,std::vector<Spent> spent):
    id_(id),mode_(mode),spent_(std::move(spent)){
    if(mode!=Mode::High&&mode!=Mode::Research)throw Invalid("mode");
    if(!count||count>64)throw Invalid("input count");
    if(count!=spent_.size())throw Invalid("count mismatch");
    for(std::size_t i=0;i<count;++i){
        if(static_cast<std::uint32_t>(spent_[i].input)!=i)throw Invalid("input reference");
        if(spent_[i].payload.size()>256)throw Invalid("payload bound");
    }
}
static void append(Bytes& out,std::uint32_t n,unsigned width){
    for(unsigned i=0;i<width;++i){out.push_back(static_cast<std::uint8_t>(n&255));n>>=8;}
}
Bytes Context::encode()const{
    Bytes out{'S','C','6',1,static_cast<std::uint8_t>(mode_)};
    append(out,static_cast<std::uint32_t>(id_),4);
    append(out,narrow(spent_.size()),2);
    for(const auto& item:spent_){
        append(out,static_cast<std::uint32_t>(item.input),2);
        append(out,narrow(item.payload.size()),2);
        out.insert(out.end(),item.payload.begin(),item.payload.end());
    }
    return out;
}
Context Context::decode(const Bytes& data){
    std::size_t pos=0;
    auto read=[&](unsigned width){
        if(width>data.size()-pos)throw Invalid("truncated");
        std::uint32_t value=0;
        for(unsigned i=0;i<width;++i)value|=std::uint32_t(data[pos++])<<(8*i);
        return value;
    };
    if(read(1)!='S'||read(1)!='C'||read(1)!='6'||read(1)!=1)throw Invalid("representation");
    auto mode=static_cast<Mode>(read(1));auto id=static_cast<ContextId>(read(4));
    auto count=read(2);if(count==0||count>64)throw Invalid("input count");
    std::vector<Spent> spent;
    for(unsigned i=0;i<count;++i){
        auto ref=static_cast<InputRef>(read(2));auto len=read(2);
        if(len>256)throw Invalid("payload bound");
        if(len>data.size()-pos)throw Invalid("truncated");
        spent.push_back({ref,Bytes(data.begin()+pos,data.begin()+pos+len)});pos+=len;
    }
    if(pos!=data.size())throw Invalid("trailing bytes");
    return Context(id,mode,count,std::move(spent));
}
}
