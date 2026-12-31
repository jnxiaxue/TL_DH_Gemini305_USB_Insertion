
int32 status                           # 求解状态：0=OK 1=SINGULAR_WRIST 2=SINGULAR_ELBOW 3=SINGULAR_SHOULDER 4=SINGULAR_ARM_ANGLE 5=BRANCH_SWITCHED（0~5 均成功）；6=UNREACHABLE 7=NO_SOLUTION 8=LIMIT_EXCEEDED 9=NOT_CONVERGED；-1=参数/模型非法 -2=未连接
string message                         # 状态描述（含失败原因）
float64[7] joints                      # 解算关节角（rad，定长 7；失败时为 NaN；6 轴第 7 位为 0）

# status 取值与 tl::KinematicsStatus 一致（0~9、-1）；-2 为驱动级未连接。
# 成功范围为 0~5（含 5=BRANCH_SWITCHED：解有效但与参考构型不同支）；6~9 为失败。
# arm_angle：7 轴作为 ψ 硬约束（未指定时须显式传 NaN）；6 轴无冗余自由度，忽略该字段。
