#pragma once
#include <cstdint>
#include <vector>
#include <string>
#include <optional>
namespace cp5 {
enum class Id : std::uint32_t {};
using Nodes = std::vector<Id>;
enum class Stage { Specified, Implemented, Tested, Analytical, MachineChecked, Refined, Qualified };
enum class Verdict { Invalid, Unsupported, Local, Review, Owner };
struct Evidence {
    std::string reference, digest, origin, reviewer, approval;
    // Synthetic fixture attestations supplied explicitly; never derived from text.
    bool integrity_checked=false, origin_checked=false, reviewer_checked=false, approval_checked=false;
    bool present() const;
};
struct Record { Id id; Stage kind; Evidence evidence; Nodes deps; };
struct Result {
    std::string error;
    Nodes order, blocked;
    std::vector<Nodes> cycles;
    std::uint64_t edges=0;
    std::optional<Id> subject, target;
};
std::uint64_t add(std::uint64_t a,std::uint64_t b);
Verdict classify(Stage from, Stage to, const Evidence& evidence);
Result verify(const std::vector<Record>& records);
}
