from setuptools import find_packages
from setuptools import setup

setup(
    name='tl_ros2_interface',
    version='3.2.0',
    packages=find_packages(
        include=('tl_ros2_interface', 'tl_ros2_interface.*')),
)
