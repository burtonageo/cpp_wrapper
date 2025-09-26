cmake_minimum_required (VERSION 4.1.0)
project(cpp_wrapper)

set(CMAKE_CXX_STANDARD 23)

add_subdirectory(${CMAKE_SOURCE_DIR}/inner_lib)

add_executable(
    ${PROJECT_NAME}
    src/main.cpp)

target_link_libraries(${PROJECT_NAME} PUBLIC inner_lib_cpp)
