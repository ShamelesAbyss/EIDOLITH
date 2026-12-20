cmake_minimum_required(VERSION 3.18)
project(eidolith_horizon_lab LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(eidolith_horizon_lab SHARED
    horizon_lab_jni.cpp
    horizon_vk_surface.cpp)
target_include_directories(eidolith_horizon_lab PRIVATE "${HORIZON_FFI_INCLUDE}")
target_link_options(eidolith_horizon_lab PRIVATE "-Wl,-z,max-page-size=16384")
target_link_libraries(eidolith_horizon_lab PRIVATE
    "${HORIZON_FFI_LIB}"
    vulkan android log dl m)
