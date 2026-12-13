cmake_minimum_required(VERSION 3.21)
project(perf_aware_programming LANGUAGES C)

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_INTERPROCEDURAL_OPTIMIZATION OFF)

option(ENABLE_SANITIZERS "Enable AddressSanitizer and UndefinedBehaviorSanitizer" OFF)

# Each scratch file is a standalone program with its own main().
file(GLOB scratch_files CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/scratch/*.c")
foreach(source IN LISTS scratch_files)
    get_filename_component(name "${source}" NAME_WE)
    add_executable(${name} "${source}")
    if(CMAKE_C_COMPILER_ID MATCHES "Clang|GNU")
        target_compile_options(${name} PRIVATE -Wall -Wextra -Wpedantic -Wconversion)
        if(ENABLE_SANITIZERS)
            target_compile_options(${name} PRIVATE -O1 -fsanitize=address,undefined)
            target_link_options(${name} PRIVATE -fsanitize=address,undefined)
        endif()
    endif()
endforeach()
