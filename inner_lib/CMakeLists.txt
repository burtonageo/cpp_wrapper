cmake_minimum_required(VERSION 4.1.0)
project(inner_lib_c C)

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
    message(FATAL_ERROR "Cargo not found - please ensure that you have a valid rust installation")
endif()

add_library(${PROJECT_NAME} INTERFACE)

add_dependencies(${PROJECT_NAME} inner_lib_rust)

if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE "debug")
endif()

string(TOLOWER ${CMAKE_BUILD_TYPE} BUILD_TY)
list(TRANSFORM DEBUG_CONFIGURATIONS TOLOWER)

if (BUILD_TY IN_LIST DEBUG_CONFIGURATIONS)
    add_custom_command(
        TARGET
            inner_lib_rust
        POST_BUILD
        COMMAND
            ${CARGO} build --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        WORKING_DIRECTORY
            ${CMAKE_CURRENT_SOURCE_DIR})

    target_link_directories(${PROJECT_NAME}
        INTERFACE
            ${CMAKE_BINARY_DIR}/inner_lib_rust/target/debug)
else()
    add_custom_command(
        TARGET
            inner_lib_rust
        POST_BUILD
        COMMAND
            ${CARGO} build --release --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        WORKING_DIRECTORY
            ${CMAKE_CURRENT_SOURCE_DIR})

    target_link_directories(${PROJECT_NAME}
        INTERFACE
            ${CMAKE_BINARY_DIR}/inner_lib_rust/target/release)
endif()

target_link_libraries(${PROJECT_NAME}
    INTERFACE inner_lib)

target_include_directories(${PROJECT_NAME}
    INTERFACE
        ${CMAKE_CURRENT_SOURCE_DIR}/include)
