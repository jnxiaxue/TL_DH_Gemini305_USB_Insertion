
int32 status                    # 0=OK；-1=参数/模型非法；-2=未连接
string message                  # 成功/失败描述
tl_ros2_interface/CartesianPose pose   # TCP 位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，6 轴为 0，7 轴 ψ 无定义时为 NaN）
