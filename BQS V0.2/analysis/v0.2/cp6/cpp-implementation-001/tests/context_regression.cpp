#include "fixtures.hpp"
#include <iostream>
#include <string>
using namespace cp6;
int main(){
    unsigned total=0,failed=0;
    auto test=[&](const char* name,bool ok){++total;if(!ok)++failed;std::cout<<name<<" "<<(ok?"PASS":"FAIL")<<"\n";};
    auto rejects=[](auto op,const char* expected){try{op();}catch(const Invalid& e){return std::string(e.what())==expected;}return false;};
    auto id=ContextId{0x01020304};std::vector<Spent> spent{{InputRef{0},{0xaa,0xbb}}};
    Context ctx(id,Mode::Research,1,spent);const auto bytes=ctx.encode();
    test("hand-derived golden bytes",bytes==fixture::golden());test("repeat",ctx.encode()==bytes);
    test("round trip",Context::decode(bytes).encode()==bytes);spent[0].payload.clear();test("ownership",ctx.encode()==bytes);
    test("empty input count",rejects([&]{Context(id,Mode::High,0,{});},"input count"));
    test("count mismatch",rejects([&]{Context(id,Mode::High,2,spent);},"count mismatch"));
    test("bad ref",rejects([&]{Context(id,Mode::High,1,{{InputRef{1},{}}});},"input reference"));
    std::vector<Spent> full;for(unsigned i=0;i<64;++i)full.push_back({InputRef{i},Bytes(256,255)});
    const auto large=Context(id,Mode::High,64,full).encode();test("maximum",Context::decode(large).encode()==large);
    test("oversize count",rejects([&]{Context(id,Mode::High,65,full);},"input count"));
    test("narrow boundary",narrow(65535)==65535&&rejects([]{narrow(65536);},"u16 overflow"));
    auto changed=bytes;changed[4]=3;test("mode",rejects([&]{Context::decode(changed);},"mode"));
    changed=bytes;changed[3]=2;test("version",rejects([&]{Context::decode(changed);},"representation"));
    changed=bytes;changed[14]=2;test("length",rejects([&]{Context::decode(changed);},"payload bound"));
    changed=bytes;changed.pop_back();test("truncated",rejects([&]{Context::decode(changed);},"truncated"));
    changed=bytes;changed.push_back(0);test("trailing",rejects([&]{Context::decode(changed);},"trailing bytes"));
    test("empty payload",Context::decode(Context(id,Mode::High,1,spent).encode()).encode()==Context(id,Mode::High,1,spent).encode());
    History a=HistoryEntry<Event::Owner>{id},b=HistoryEntry<Event::Signature>{id};
    test("history domains",a.index()!=b.index()&&std::variant_size_v<History> == 7);
    std::cout<<"total="<<total<<" failed="<<failed<<"\n";return failed!=0;
}
