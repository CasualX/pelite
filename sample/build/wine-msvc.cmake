set(CMAKE_SYSTEM_NAME Windows)
set(CMAKE_SYSTEM_VERSION 10.0)
set(CMAKE_MSVC_DEBUG_INFORMATION_FORMAT Embedded)
set(CMAKE_TRY_COMPILE_TARGET_TYPE STATIC_LIBRARY)

list(APPEND CMAKE_TRY_COMPILE_PLATFORM_VARIABLES
    PELITE_MSVC_DIR PELITE_SDK_DIR PELITE_SDK_VERSION PELITE_ARCH)

if(NOT PELITE_ARCH MATCHES "^(x86|x64)$")
    message(FATAL_ERROR "Set PELITE_ARCH to x86 or x64")
endif()
find_program(WINE_EXECUTABLE wine REQUIRED)
find_program(HOST_PYTHON_EXECUTABLE python3 REQUIRED)

set(msvc_bin "${PELITE_MSVC_DIR}/bin/Hostx64/${PELITE_ARCH}")
set(sdk_bin "${PELITE_SDK_DIR}/bin/${PELITE_SDK_VERSION}/x64")
set(sdk_include "${PELITE_SDK_DIR}/Include/${PELITE_SDK_VERSION}")
set(sdk_lib "${PELITE_SDK_DIR}/Lib/${PELITE_SDK_VERSION}")

function(wine_path_list result)
    set(paths)
    foreach(path IN LISTS ARGN)
        string(REPLACE "/" "\\" path "${path}")
        list(APPEND paths "Z:${path}")
    endforeach()
    set(${result} "${paths}" PARENT_SCOPE)
endfunction()
wine_path_list(include_paths
    "${PELITE_MSVC_DIR}/include" "${sdk_include}/ucrt" "${sdk_include}/shared" "${sdk_include}/um")
wine_path_list(lib_paths
    "${PELITE_MSVC_DIR}/lib/${PELITE_ARCH}" "${sdk_lib}/ucrt/${PELITE_ARCH}" "${sdk_lib}/um/${PELITE_ARCH}")
wine_path_list(sdk_path "${sdk_bin}")

function(shell_quote result value)
    string(REPLACE "'" "'\"'\"'" value "${value}")
    set(${result} "'${value}'" PARENT_SCOPE)
endfunction()
shell_quote(launcher_include "${include_paths}")
shell_quote(launcher_lib "${lib_paths}")
shell_quote(launcher_sdk "${sdk_path}")
shell_quote(launcher_python "${HOST_PYTHON_EXECUTABLE}")
shell_quote(launcher_runner "${CMAKE_CURRENT_LIST_DIR}/wine-tool.py")
shell_quote(launcher_wine "${WINE_EXECUTABLE}")

set(wine_tools "${CMAKE_BINARY_DIR}/wine-tools")
file(MAKE_DIRECTORY "${wine_tools}")
foreach(tool IN ITEMS cl link lib rc mt mc)
    if(tool MATCHES "^(cl|link|lib)$")
        set(executable "${msvc_bin}/${tool}.exe")
    else()
        set(executable "${sdk_bin}/${tool}.exe")
    endif()
    if(NOT EXISTS "${executable}")
        message(FATAL_ERROR "Cannot find ${executable}")
    endif()
    shell_quote(launcher_executable "${executable}")
    set(launcher "${wine_tools}/${tool}")
    file(WRITE "${launcher}"
        "#!/bin/sh\n"
        "export INCLUDE=${launcher_include} LIB=${launcher_lib}\n"
        "export WINEPATH=${launcher_sdk}\"\${WINEPATH:+;$WINEPATH}\"\n"
        "exec ${launcher_python} ${launcher_runner} ${launcher_wine} ${launcher_executable} \"$@\"\n")
    file(CHMOD "${launcher}" PERMISSIONS OWNER_READ OWNER_WRITE OWNER_EXECUTE GROUP_READ GROUP_EXECUTE WORLD_READ WORLD_EXECUTE)
endforeach()

set(CMAKE_CXX_COMPILER "${wine_tools}/cl")
set(CMAKE_LINKER "${wine_tools}/link")
set(CMAKE_AR "${wine_tools}/lib")
set(CMAKE_RC_COMPILER "${wine_tools}/rc")
set(CMAKE_MT "${wine_tools}/mt")
set(PELITE_MESSAGE_COMPILER "${wine_tools}/mc")
