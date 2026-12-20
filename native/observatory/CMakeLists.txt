cmake_minimum_required(VERSION 3.16)
project(eidolith_observatory LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(EIDOLITH_SDK_DIR "" CACHE PATH "Path to staged EIDOLITH Horizon v2 SDK directory")
set(VULKAN_INCLUDE_DIR "" CACHE PATH "Path containing vulkan/vulkan.h")
set(SHADER_SPV_PATH "" CACHE FILEPATH "Compiled horizon_render.comp.spv")

if(NOT EIDOLITH_SDK_DIR)
    message(FATAL_ERROR "Pass -DEIDOLITH_SDK_DIR=<staged sdk>")
endif()
if(NOT VULKAN_INCLUDE_DIR)
    message(FATAL_ERROR "Pass -DVULKAN_INCLUDE_DIR=<dir containing vulkan/vulkan.h>")
endif()

add_executable(eidolith_observatory main.cpp)
target_include_directories(eidolith_observatory PRIVATE
    "${EIDOLITH_SDK_DIR}/include"
    "${VULKAN_INCLUDE_DIR}")
target_compile_definitions(eidolith_observatory PRIVATE
    VK_NO_PROTOTYPES
    DEFAULT_SHADER_SPV="${SHADER_SPV_PATH}")

if(WIN32)
    target_compile_options(eidolith_observatory PRIVATE /W4 /WX)
    target_link_libraries(eidolith_observatory PRIVATE
        "${EIDOLITH_SDK_DIR}/lib/eidolith_ffi.lib"
        ws2_32 userenv bcrypt ntdll synchronization)
else()
    target_compile_options(eidolith_observatory PRIVATE -Wall -Wextra -Werror)
    target_link_libraries(eidolith_observatory PRIVATE
        "${EIDOLITH_SDK_DIR}/lib/libeidolith_ffi.a"
        dl pthread m)
endif()
