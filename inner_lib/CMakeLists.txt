cmake_minimum_required(VERSION 4.1.0)
project(inner_lib_c C)

set(INNER_LIB_CARGO_PROFILE "debug"
    CACHE STRING "Cargo profile used to build inner_lib rust library with")

add_custom_target(inner_lib_rust
    DEPENDS
        ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        ${CMAKE_CURRENT_SOURCE_DIR}/src/lib.rs)

target_sources(inner_lib_rust
    PRIVATE
        ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml 
        ${CMAKE_CURRENT_SOURCE_DIR}/src/lib.rs
        ${CMAKE_CURRENT_SOURCE_DIR}/include/inner_lib/inner_lib.h)

if(MSVC)
    set(INNER_LIB_LIBRARY_NAME inner_lib.lib)
else()
    set(INNER_LIB_LIBRARY_NAME libinner_lib.a)
endif()

find_program(CARGO cargo)
if(NOT CARGO)
    message(FATAL_ERROR "Cargo not found - please ensure that you have a valid rust installation")
endif()

add_library(${PROJECT_NAME} INTERFACE)

if(CMAKE_BUILD_TYPE)
    string(TOLOWER ${CMAKE_BUILD_TYPE} CMAKE_BUILD_TYPE)
endif()
if(INNER_LIB_CARGO_PROFILE)
    string(TOLOWER ${INNER_LIB_CARGO_PROFILE} INNER_LIB_CARGO_PROFILE)
endif()
if(DEBUG_CONFIGURATIONS)
    list(TRANSFORM DEBUG_CONFIGURATIONS TOLOWER)
endif()

if((INNER_LIB_CARGO_PROFILE) AND NOT ((${INNER_LIB_CARGO_PROFILE} STREQUAL "debug") OR (${INNER_LIB_CARGO_PROFILE} STREQUAL "release")))
    set(LIBRARY_PATH ${CMAKE_BINARY_DIR}/inner_lib_rust/target/${INNER_LIB_CARGO_PROFILE}/${INNER_LIB_LIBRARY_NAME})
    set(CARGO_COMMAND ${CARGO} build --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --profile ${INNER_LIB_CARGO_PROFILE})
elseif((NOT CMAKE_BUILD_TYPE IN_LIST DEBUG_CONFIGURATIONS) OR (${INNER_LIB_CARGO_PROFILE} STREQUAL "release"))
    set(LIBRARY_PATH ${CMAKE_BINARY_DIR}/inner_lib_rust/target/release/${INNER_LIB_LIBRARY_NAME})
    set(CARGO_COMMAND ${CARGO} build --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target --release)
else()
    set(LIBRARY_PATH ${CMAKE_BINARY_DIR}/inner_lib_rust/target/debug/${INNER_LIB_LIBRARY_NAME})
    set(CARGO_COMMAND ${CARGO} build --target-dir ${CMAKE_BINARY_DIR}/inner_lib_rust/target)
endif()

add_custom_command(
    TARGET
        inner_lib_rust
    POST_BUILD
    COMMAND
        ${CARGO_COMMAND}
    BYPRODUCTS
        ${LIBRARY_PATH}
    WORKING_DIRECTORY
        ${CMAKE_CURRENT_SOURCE_DIR})

target_link_libraries(${PROJECT_NAME}
    INTERFACE
        ${LIBRARY_PATH})

add_dependencies(${PROJECT_NAME} inner_lib_rust)

target_include_directories(${PROJECT_NAME}
    INTERFACE
        ${CMAKE_CURRENT_SOURCE_DIR}/include)
