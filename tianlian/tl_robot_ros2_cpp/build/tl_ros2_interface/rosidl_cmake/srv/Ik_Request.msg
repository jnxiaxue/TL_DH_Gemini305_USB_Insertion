# 本地逆运动学（基坐标系 TCP 位姿 → 关节角）
# 控制器逆解请用 /tl_driver/coord_transform（origin_coord=1/3 → target_coord=0）。
# 单位遵循 REP 103：pose 的 position 为 m、rpy 为 rad；joints 与 reference_pos 为 rad。
int32 frame                            # 输入位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
tl_ros2_interface/CartesianPose pose   # 目标位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，7 轴硬约束，6 轴忽略）
int32 form                             # 形态（0=默认/自动；1~8 指定分支）
float64[] reference_pos                # 逆解参考关节角（rad，必填；6 或 7 元素，不少于本体轴数）

