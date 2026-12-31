# 正运动学（关节角 → 基坐标系 TCP 位姿，本地模型）
# 单位遵循 REP 103：joints 为 rad；pose 的 position 为 m、rpy 为 rad。
int32 frame                     # 输出位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
float64[] joints                # 关节角，6 或 7 元素（不少于本体轴数，rad；6 轴第 7 位为外部轴，本地模型忽略）

