set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
g++ -std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror -Iinclude src/context.cpp tests/context_regression.cpp -o "$tmp/reg"
"$tmp/reg" >regression.log
"$tmp/reg" >repeat.log
cmp regression.log repeat.log
g++ -std=c++17 -O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all -no-pie -Iinclude src/context.cpp tests/context_regression.cpp -o "$tmp/san"
ASAN_OPTIONS=detect_leaks=0 "$tmp/san" >sanitizer.log
cmp regression.log sanitizer.log
