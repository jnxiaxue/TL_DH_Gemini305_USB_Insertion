# Install script for directory: /home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface

# Set the install prefix
if(NOT DEFINED CMAKE_INSTALL_PREFIX)
  set(CMAKE_INSTALL_PREFIX "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/install/tl_ros2_interface")
endif()
string(REGEX REPLACE "/$" "" CMAKE_INSTALL_PREFIX "${CMAKE_INSTALL_PREFIX}")

# Set the install configuration name.
if(NOT DEFINED CMAKE_INSTALL_CONFIG_NAME)
  if(BUILD_TYPE)
    string(REGEX REPLACE "^[^A-Za-z0-9_]+" ""
           CMAKE_INSTALL_CONFIG_NAME "${BUILD_TYPE}")
  else()
    set(CMAKE_INSTALL_CONFIG_NAME "")
  endif()
  message(STATUS "Install configuration: \"${CMAKE_INSTALL_CONFIG_NAME}\"")
endif()

# Set the component getting installed.
if(NOT CMAKE_INSTALL_COMPONENT)
  if(COMPONENT)
    message(STATUS "Install component: \"${COMPONENT}\"")
    set(CMAKE_INSTALL_COMPONENT "${COMPONENT}")
  else()
    set(CMAKE_INSTALL_COMPONENT)
  endif()
endif()

# Install shared libraries without execute permission?
if(NOT DEFINED CMAKE_INSTALL_SO_NO_EXE)
  set(CMAKE_INSTALL_SO_NO_EXE "1")
endif()

# Is this installation the result of a crosscompile?
if(NOT DEFINED CMAKE_CROSSCOMPILING)
  set(CMAKE_CROSSCOMPILING "FALSE")
endif()

# Set default install directory permissions.
if(NOT DEFINED CMAKE_OBJDUMP)
  set(CMAKE_OBJDUMP "/usr/bin/objdump")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/ament_index/resource_index/rosidl_interfaces" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_index/share/ament_index/resource_index/rosidl_interfaces/tl_ros2_interface")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_c/tl_ros2_interface/" REGEX "/[^/]*\\.h$")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/opt/ros/humble/lib/python3.10/site-packages/ament_package/template/environment_hook/library_path.sh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/library_path.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_generator_c.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so"
         OLD_RPATH "/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_c.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_typesupport_fastrtps_c/tl_ros2_interface/" REGEX "/[^/]*\\.cpp$" EXCLUDE)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_c.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_typesupport_introspection_c/tl_ros2_interface/" REGEX "/[^/]*\\.h$")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_introspection_c.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_c.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_c.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_c.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_cpp/tl_ros2_interface/" REGEX "/[^/]*\\.hpp$")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_typesupport_fastrtps_cpp/tl_ros2_interface/" REGEX "/[^/]*\\.cpp$" EXCLUDE)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so"
         OLD_RPATH "/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_fastrtps_cpp.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/include/tl_ros2_interface/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_typesupport_introspection_cpp/tl_ros2_interface/" REGEX "/[^/]*\\.hpp$")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so"
         OLD_RPATH "/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_introspection_cpp.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/libtl_ros2_interface__rosidl_typesupport_cpp.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so"
         OLD_RPATH "/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_typesupport_cpp.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/pythonpath.sh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/pythonpath.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface-2.0.1-py3.10.egg-info" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_python/tl_ros2_interface/tl_ros2_interface.egg-info/")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface/" REGEX "/[^/]*\\.pyc$" EXCLUDE REGEX "/\\_\\_pycache\\_\\_$" EXCLUDE)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  execute_process(
        COMMAND
        "/usr/bin/python3" "-m" "compileall"
        "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/install/tl_ros2_interface/local/lib/python3.10/dist-packages/tl_ros2_interface"
      )
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface:/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_fastrtps_c.cpython-310-x86_64-linux-gnu.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface:/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_introspection_c.cpython-310-x86_64-linux-gnu.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface:/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/local/lib/python3.10/dist-packages/tl_ros2_interface/tl_ros2_interface_s__rosidl_typesupport_c.cpython-310-x86_64-linux-gnu.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so")
    file(RPATH_CHECK
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so"
         RPATH "")
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/lib" TYPE SHARED_LIBRARY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_py/tl_ros2_interface/libtl_ros2_interface__rosidl_generator_py.so")
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so" AND
     NOT IS_SYMLINK "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so")
    file(RPATH_CHANGE
         FILE "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so"
         OLD_RPATH "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface:/opt/ros/humble/lib:"
         NEW_RPATH "")
    if(CMAKE_INSTALL_DO_STRIP)
      execute_process(COMMAND "/usr/bin/strip" "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/lib/libtl_ros2_interface__rosidl_generator_py.so")
    endif()
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/ament_index/resource_index/rust_packages" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_index/share/ament_index/resource_index/rust_packages/tl_ros2_interface")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE DIRECTORY FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_generator_rs/tl_ros2_interface/rust")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ArmStatus.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/MoveCommand.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/CartesianPose.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ToolParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ModbusTCPParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ModbusRTUParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ModbusMasterParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/RobotDHParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/JobFileName.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/RobotJointParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ObjectInfo.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/msg/ServolMove.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetSpeed.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetSpeed.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/Jogging.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetDragMode.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/TrackSave.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/TrackPlayback.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetToolParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetUserCoord.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetAxisZeroPos.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetCurrentCoord.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetCurrentCoord.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetCoordNum.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetCoordNum.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/ToolHandCalib.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetDigitalOutput.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetDigitalInputOutput.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/ModbusWrite.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/ModbusRead.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/CoordTransform.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetPosReachable.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetDHParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetDHParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetAllJobFileName.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/JobRun.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/JobInsertMove.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetGlobalPos.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetGlobalPos.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/OpenServoJ.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetCurrentMode.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetCurrentMode.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/QueueMotionSetStatus.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/QueueMotionMoveJ.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetRobotState.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetRobotJointParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetRobotJointParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetJointTemperature.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetJointVoltage.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetMotorCurrent.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetJointSoftwareVersion.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/RestoreDefaultDHParam.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/LogDownload.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetPosTransform.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/SetControllerIP.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetCurrentMotorTorque.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_adapter/tl_ros2_interface/srv/GetCurrentLineJointSpeed.idl")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ArmStatus.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/MoveCommand.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/CartesianPose.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ToolParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ModbusTCPParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ModbusRTUParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ModbusMasterParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/RobotDHParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/JobFileName.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/RobotJointParam.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ObjectInfo.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/msg" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/msg/ServolMove.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetSpeed.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetSpeed_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetSpeed_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetSpeed.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetSpeed_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetSpeed_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/Jogging.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/Jogging_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/Jogging_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetDragMode.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDragMode_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDragMode_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/TrackSave.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/TrackSave_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/TrackSave_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/TrackPlayback.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/TrackPlayback_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/TrackPlayback_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetToolParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetToolParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetToolParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetUserCoord.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetUserCoord_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetUserCoord_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetAxisZeroPos.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetAxisZeroPos_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetAxisZeroPos_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetCurrentCoord.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCurrentCoord_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCurrentCoord_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetCurrentCoord.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentCoord_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentCoord_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetCoordNum.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCoordNum_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCoordNum_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetCoordNum.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCoordNum_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCoordNum_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/ToolHandCalib.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ToolHandCalib_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ToolHandCalib_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetDigitalOutput.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDigitalOutput_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDigitalOutput_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetDigitalInputOutput.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetDigitalInputOutput_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetDigitalInputOutput_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/ModbusWrite.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ModbusWrite_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ModbusWrite_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/ModbusRead.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ModbusRead_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/ModbusRead_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/CoordTransform.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/CoordTransform_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/CoordTransform_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetPosReachable.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetPosReachable_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetPosReachable_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetDHParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDHParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetDHParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetDHParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetDHParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetDHParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetAllJobFileName.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetAllJobFileName_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetAllJobFileName_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/JobRun.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/JobRun_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/JobRun_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/JobInsertMove.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/JobInsertMove_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/JobInsertMove_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetGlobalPos.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetGlobalPos_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetGlobalPos_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetGlobalPos.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetGlobalPos_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetGlobalPos_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/OpenServoJ.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/OpenServoJ_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/OpenServoJ_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetCurrentMode.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCurrentMode_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetCurrentMode_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetCurrentMode.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentMode_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentMode_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/QueueMotionSetStatus.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/QueueMotionSetStatus_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/QueueMotionSetStatus_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/QueueMotionMoveJ.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/QueueMotionMoveJ_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/QueueMotionMoveJ_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetRobotState.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetRobotState_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetRobotState_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetRobotJointParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetRobotJointParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetRobotJointParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetRobotJointParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetRobotJointParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetRobotJointParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetJointTemperature.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointTemperature_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointTemperature_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetJointVoltage.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointVoltage_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointVoltage_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetMotorCurrent.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetMotorCurrent_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetMotorCurrent_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetJointSoftwareVersion.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointSoftwareVersion_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetJointSoftwareVersion_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/RestoreDefaultDHParam.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/RestoreDefaultDHParam_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/RestoreDefaultDHParam_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/LogDownload.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/LogDownload_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/LogDownload_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetPosTransform.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetPosTransform_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetPosTransform_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/SetControllerIP.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetControllerIP_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/SetControllerIP_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetCurrentMotorTorque.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentMotorTorque_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentMotorTorque_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/srv/GetCurrentLineJointSpeed.srv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentLineJointSpeed_Request.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/srv" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/srv/GetCurrentLineJointSpeed_Response.msg")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/ament_index/resource_index/package_run_dependencies" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_index/share/ament_index/resource_index/package_run_dependencies/tl_ros2_interface")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/ament_index/resource_index/parent_prefix_path" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_index/share/ament_index/resource_index/parent_prefix_path/tl_ros2_interface")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/opt/ros/humble/share/ament_cmake_core/cmake/environment_hooks/environment/ament_prefix_path.sh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/ament_prefix_path.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/opt/ros/humble/share/ament_cmake_core/cmake/environment_hooks/environment/path.sh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/environment" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/path.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/local_setup.bash")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/local_setup.sh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/local_setup.zsh")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/local_setup.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_environment_hooks/package.dsv")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/ament_index/resource_index/packages" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_index/share/ament_index/resource_index/packages/tl_ros2_interface")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_cppExport.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_typesupport_fastrtps_cppExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_introspection_cppExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/tl_ros2_interface__rosidl_typesupport_cppExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  if(EXISTS "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport.cmake")
    file(DIFFERENT EXPORT_FILE_CHANGED FILES
         "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport.cmake"
         "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport.cmake")
    if(EXPORT_FILE_CHANGED)
      file(GLOB OLD_CONFIG_FILES "$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport-*.cmake")
      if(OLD_CONFIG_FILES)
        message(STATUS "Old export file \"$ENV{DESTDIR}${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport.cmake\" will be replaced.  Removing files [${OLD_CONFIG_FILES}].")
        file(REMOVE ${OLD_CONFIG_FILES})
      endif()
    endif()
  endif()
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport.cmake")
  if("${CMAKE_INSTALL_CONFIG_NAME}" MATCHES "^()$")
    file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/CMakeFiles/Export/share/tl_ros2_interface/cmake/export_tl_ros2_interface__rosidl_generator_pyExport-noconfig.cmake")
  endif()
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/rosidl_cmake-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_export_dependencies/ament_cmake_export_dependencies-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_export_include_directories/ament_cmake_export_include_directories-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_export_libraries/ament_cmake_export_libraries-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_export_targets/ament_cmake_export_targets-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/rosidl_cmake_export_typesupport_targets-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/rosidl_cmake/rosidl_cmake_export_typesupport_libraries-extras.cmake")
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface/cmake" TYPE FILE FILES
    "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_core/tl_ros2_interfaceConfig.cmake"
    "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/ament_cmake_core/tl_ros2_interfaceConfig-version.cmake"
    )
endif()

if("x${CMAKE_INSTALL_COMPONENT}x" STREQUAL "xUnspecifiedx" OR NOT CMAKE_INSTALL_COMPONENT)
  file(INSTALL DESTINATION "${CMAKE_INSTALL_PREFIX}/share/tl_ros2_interface" TYPE FILE FILES "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/src/tl_ros2_interface/package.xml")
endif()

if(NOT CMAKE_INSTALL_LOCAL_ONLY)
  # Include the install script for each subdirectory.
  include("/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/tl_ros2_interface__py/cmake_install.cmake")
  include("/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/tl_ros2_interface__rs/cmake_install.cmake")

endif()

if(CMAKE_INSTALL_COMPONENT)
  set(CMAKE_INSTALL_MANIFEST "install_manifest_${CMAKE_INSTALL_COMPONENT}.txt")
else()
  set(CMAKE_INSTALL_MANIFEST "install_manifest.txt")
endif()

string(REPLACE ";" "\n" CMAKE_INSTALL_MANIFEST_CONTENT
       "${CMAKE_INSTALL_MANIFEST_FILES}")
file(WRITE "/home/robot/TL_DH_Gemini305_USB_Insertion/tianlian/tianlian-API(ROS2)-PC2403/tl_robot_ros2-2.0.1/build/tl_ros2_interface/${CMAKE_INSTALL_MANIFEST}"
     "${CMAKE_INSTALL_MANIFEST_CONTENT}")
