# SPDX-License-Identifier: Apache-2.0
cmake_minimum_required(VERSION 3.18)
project(cosmogenesis_probe_cpp LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

if(NOT DEFINED EIDOLITH_SDK_DIR)
    set(EIDOLITH_SDK_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../engine/eidolith-ffi")
endif()

add_executable(cosmogenesis_probe_cpp main.cpp)
target_include_directories(cosmogenesis_probe_cpp PRIVATE "${EIDOLITH_SDK_DIR}/include")
if(DEFINED EIDOLITH_FFI_LIB)
    target_link_libraries(cosmogenesis_probe_cpp PRIVATE "${EIDOLITH_FFI_LIB}")
endif()
if(WIN32)
    target_link_libraries(cosmogenesis_probe_cpp PRIVATE ws2_32 userenv bcrypt ntdll synchronization)
elseif(UNIX AND NOT APPLE)
    target_link_libraries(cosmogenesis_probe_cpp PRIVATE dl pthread m)
endif()
