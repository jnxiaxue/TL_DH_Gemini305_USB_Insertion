#----------------------------------------------------------------
# Generated CMake target import file.
#----------------------------------------------------------------

# Commands may need to know the format version.
set(CMAKE_IMPORT_FILE_VERSION 1)

# Import target "tl_hardware::tl_hardware" for configuration ""
set_property(TARGET tl_hardware::tl_hardware APPEND PROPERTY IMPORTED_CONFIGURATIONS NOCONFIG)
set_target_properties(tl_hardware::tl_hardware PROPERTIES
  IMPORTED_LOCATION_NOCONFIG "${_IMPORT_PREFIX}/lib/libtl_hardware.so"
  IMPORTED_SONAME_NOCONFIG "libtl_hardware.so"
  )

list(APPEND _IMPORT_CHECK_TARGETS tl_hardware::tl_hardware )
list(APPEND _IMPORT_CHECK_FILES_FOR_tl_hardware::tl_hardware "${_IMPORT_PREFIX}/lib/libtl_hardware.so" )

# Commands beyond this point should not need to know the version.
set(CMAKE_IMPORT_FILE_VERSION)
