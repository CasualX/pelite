cmake_minimum_required(VERSION 3.26)
project(pelite_sample LANGUAGES CXX)

if(NOT WIN32 OR NOT CMAKE_CXX_COMPILER_ID STREQUAL "MSVC")
    message(FATAL_ERROR "The native sample requires an MSVC Windows toolchain")
endif()
if(NOT CMAKE_CONFIGURATION_TYPES AND NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build configuration" FORCE)
endif()

if(CMAKE_CXX_COMPILER_ARCHITECTURE_ID STREQUAL "X86")
    set(arch x86)
    set(sample_name sample)
    set(ordinal_symbol htons@4)
    set(arch_link_options /SAFESEH)
elseif(CMAKE_CXX_COMPILER_ARCHITECTURE_ID STREQUAL "x64")
    set(arch x64)
    set(sample_name sample64)
    set(ordinal_symbol htons)
    set(arch_compile_options /guard:ehcont)
    set(arch_link_options /HIGHENTROPYVA /CETCOMPAT /GUARD:EHCONT)
else()
    message(FATAL_ERROR "The native sample requires an x86 or x64 MSVC target")
endif()

find_package(Python3 REQUIRED COMPONENTS Interpreter)
find_program(PELITE_MESSAGE_COMPILER NAMES mc.exe mc REQUIRED)

set(source_dir "${CMAKE_CURRENT_SOURCE_DIR}/src")
set(build_scripts "${CMAKE_CURRENT_SOURCE_DIR}/build")
set(generated "${CMAKE_CURRENT_BINARY_DIR}/generated")
file(MAKE_DIRECTORY "${generated}")

set(images "${generated}/report.ico" "${generated}/report.cur" "${generated}/colors.bmp")
add_custom_command(OUTPUT ${images}
    COMMAND Python3::Interpreter "${build_scripts}/make-images.py"
    DEPENDS "${build_scripts}/make-images.py"
    WORKING_DIRECTORY "${generated}"
    VERBATIM)

set(message_header "${generated}/messages.h")
set(message_resource "${generated}/messages.res")
add_custom_command(OUTPUT "${message_header}" "${message_resource}"
    BYPRODUCTS "${generated}/messages.rc" "${generated}/Status0409.bin" "${generated}/Status040C.bin"
    COMMAND "${PELITE_MESSAGE_COMPILER}" -um -U -h . -r . "${source_dir}/messages.mc"
    COMMAND "${CMAKE_RC_COMPILER}" /nologo /fo messages.res messages.rc
    DEPENDS "${source_dir}/messages.mc"
    WORKING_DIRECTORY "${generated}"
    VERBATIM)

set(sample_resource "${generated}/sample.res")
add_custom_command(OUTPUT "${sample_resource}"
    COMMAND "${CMAKE_RC_COMPILER}" /nologo /i "${source_dir}"
        /d "SAMPLE_FILENAME=\"${sample_name}.dll\"" /fo sample.res "${source_dir}/sample.rc"
    DEPENDS ${images} "${source_dir}/sample.rc" "${source_dir}/sample-resources.h"
        "${source_dir}/sample.manifest" "${source_dir}/report-schema.json" "${source_dir}/report-help.html"
    WORKING_DIRECTORY "${generated}"
    VERBATIM)
set_source_files_properties("${message_resource}" "${sample_resource}" PROPERTIES EXTERNAL_OBJECT TRUE)

set(network_def "${generated}/network.def")
set(network_lib "${generated}/network.lib")
file(GENERATE OUTPUT "${network_def}" CONTENT "LIBRARY WS2_32.dll\nEXPORTS\n    ${ordinal_symbol} @9 NONAME\n")
add_custom_command(OUTPUT "${network_lib}"
    BYPRODUCTS "${generated}/network.exp"
    COMMAND "${CMAKE_AR}" /NOLOGO "/MACHINE:${arch}" /DEF:network.def /OUT:network.lib
    DEPENDS "${network_def}"
    WORKING_DIRECTORY "${generated}"
    VERBATIM)
add_custom_target(ordinal_import_library DEPENDS "${network_lib}")

add_library(native_sample SHARED src/sample.cpp src/inheritance.cpp src/sample.def
    "${message_header}" "${message_resource}" "${sample_resource}")
add_dependencies(native_sample ordinal_import_library)
target_include_directories(native_sample PRIVATE "${generated}")
target_compile_features(native_sample PRIVATE cxx_std_17)
target_compile_options(native_sample PRIVATE /W4 /WX /GS /Gy /GR /guard:cf ${arch_compile_options} /EHsc /utf-8)
set_source_files_properties(src/inheritance.cpp PROPERTIES COMPILE_OPTIONS "/Od;/Ob0")
set_target_properties(native_sample PROPERTIES OUTPUT_NAME "${sample_name}"
    MSVC_RUNTIME_LIBRARY MultiThreaded MSVC_DEBUG_INFORMATION_FORMAT Embedded CXX_EXTENSIONS OFF)
target_link_options(native_sample PRIVATE /WX /MANIFEST:NO /INCREMENTAL:NO /OPT:REF /OPT:NOICF
    /DEBUG:FULL /Brepro "/PDBALTPATH:${sample_name}.pdb" /DYNAMICBASE /NXCOMPAT /GUARD:CF
    /DELAYLOAD:version.dll /DELAY:UNLOAD ${arch_link_options})
target_link_libraries(native_sample PRIVATE kernel32.lib user32.lib version.lib delayimp.lib "${network_lib}")

option(PELITE_SAMPLE_SIGN "Sign the native fixture with a temporary test certificate" ON)
if(PELITE_SAMPLE_SIGN)
    find_program(PELITE_OPENSSL NAMES openssl REQUIRED)
    find_program(PELITE_OSSLSIGNCODE NAMES osslsigncode REQUIRED)
    set(signing_tools --sign "${PELITE_OPENSSL}" "${PELITE_OSSLSIGNCODE}")
endif()

set(fixture_dll "${CMAKE_CURRENT_BINARY_DIR}/fixtures/$<CONFIG>/${sample_name}.dll")
add_custom_command(OUTPUT "${fixture_dll}"
    COMMAND Python3::Interpreter "${build_scripts}/finalize-image.py" $<TARGET_FILE:native_sample>
        "${fixture_dll}" ${signing_tools}
    DEPENDS native_sample "${build_scripts}/finalize-image.py"
    VERBATIM)
add_custom_target(native_fixture ALL DEPENDS "${fixture_dll}")
install(FILES "${fixture_dll}" DESTINATION bin COMPONENT Native)
