#pragma once
#include <cstdint>
#include <vector>
#include <stdexcept>
#include <variant>
namespace cp6 {
using Bytes=std::vector<std::uint8_t>;
enum class ContextId:std::uint32_t {};
enum class InputRef:std::uint32_t {};
enum class Mode:std::uint8_t { High=1, Research=2 };
enum class Event { Owner, Request, Signature, Published, Replacement, Abandoned, Accepted };
template<Event E> struct HistoryEntry {ContextId fixture;};
using History=std::variant<HistoryEntry<Event::Owner>,HistoryEntry<Event::Request>,
HistoryEntry<Event::Signature>,HistoryEntry<Event::Published>,HistoryEntry<Event::Replacement>,
HistoryEntry<Event::Abandoned>,HistoryEntry<Event::Accepted>>;
struct Spent {InputRef input; Bytes payload;};
struct Invalid:std::runtime_error {using std::runtime_error::runtime_error;};
std::uint16_t narrow(std::size_t);
class Context {
    ContextId id_; Mode mode_; std::vector<Spent> spent_;
public:
    Context(ContextId,Mode,std::size_t,std::vector<Spent>);
    Bytes encode() const;
    static Context decode(const Bytes&);
};
}
