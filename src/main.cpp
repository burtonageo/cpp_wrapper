#include <iostream>

#include "inner_lib/inner_lib.h"

int main(int argc, const char* argv[]) {
    const auto result = inner_lib_add(24, 53);
    std::cout << "Hello, World " << result << std::endl;
    return 0;
}
