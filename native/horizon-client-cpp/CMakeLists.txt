cmake_minimum_required(VERSION 3.16)
project(eidolith_horizon_cpp_client LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(EIDOLITH_SDK_DIR "" CACHE PATH "Path to staged EIDOLITH Horizon v2 SDK directory")
if(NOT EIDOLITH_SDK_DIR)
    message(FATAL_ERROR "Pass -DEIDOLITH_SDK_DIR=<staged sdk path>")
endif()

add_executable(horizon_cpp_client main.cpp)
target_include_directories(horizon_cpp_client PRIVATE "${EIDOLITH_SDK_DIR}/include")
if(WIN32)
    target_compile_options(horizon_cpp_client PRIVATE /W4 /WX)
    target_link_libraries(horizon_cpp_client PRIVATE
        "${EIDOLITH_SDK_DIR}/lib/eidolith_ffi.lib"
        ws2_32 userenv bcrypt ntdll synchronization)
else()
    target_compile_options(horizon_cpp_client PRIVATE -Wall -Wextra -Werror)
    target_link_libraries(horizon_cpp_client PRIVATE
        "${EIDOLITH_SDK_DIR}/lib/libeidolith_ffi.a"
        dl pthread m)
endif()
