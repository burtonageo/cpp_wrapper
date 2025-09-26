cmake_minimum_required (VERSION 4.1.0)
project(inner_lib_cpp)

add_custom_target(inner_lib_rust
    DEPENDS
        ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        ${CMAKE_CURRENT_SOURCE_DIR}/src/lib.rs
        ${CMAKE_CURRENT_SOURCE_DIR}/include/inner_lib/inner_lib.h)

target_sources(inner_lib_rust
    PRIVATE
        ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml 
        ${CMAKE_CURRENT_SOURCE_DIR}/src/lib.rs
        ${CMAKE_CURRENT_SOURCE_DIR}/include/inner_lib/inner_lib.h)

find_program(CARGO cargo)
if(NOT CARGO)
    message(FATAL_ERROR "Cargo not found")
endif()

add_custom_command(
    TARGET
        inner_lib_rust
    POST_BUILD
    COMMAND
        ${CARGO} build --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
    BYPRODUCTS
        ${CMAKE_BINARY_DIR}/inner_lib_rust/target/debug/libinner_lib.a
    WORKING_DIRECTORY
        ${CMAKE_CURRENT_SOURCE_DIR})

add_custom_command(
    TARGET
        inner_lib_rust
    POST_BUILD
    COMMAND
        ${CARGO} build --release --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
    BYPRODUCTS
        ${CMAKE_BINARY_DIR}/inner_lib_rust/target/release/libinner_lib.a
    WORKING_DIRECTORY
        ${CMAKE_CURRENT_SOURCE_DIR})

add_library(${PROJECT_NAME} INTERFACE)

add_dependencies(${PROJECT_NAME} inner_lib_rust)

target_link_libraries(${PROJECT_NAME}
    INTERFACE
        debug ${CMAKE_BINARY_DIR}/inner_lib_rust/target/debug/libinner_lib.a
        optimized ${CMAKE_BINARY_DIR}/inner_lib_rust/target/release/libinner_lib.a)

target_include_directories(${PROJECT_NAME}
    INTERFACE
        ${CMAKE_CURRENT_SOURCE_DIR}/include)
