# Log Demo 项目

本项目演示了在 Rust 中使用 `log` 和 `tracing` 两个日志库的方法，展示了它们之间的兼容性以及如何通过配置文件控制日志行为。

## 项目结构

```text
log_demo/
├── src/
│   └── main.rs          # 日志功能实现和测试代码
├── config.example.toml  # 配置文件示例
├── Cargo.toml           # 项目依赖配置
└── README.md            # 项目说明文件
```

## 功能特性

1. **日志库集成**：
   - 集成 `log` 和 `tracing` 两个日志库
   - 展示两个库之间的兼容性

2. **日志级别控制**：
   - 支持 trace, debug, info, warn, error 五种日志级别
   - 可通过配置文件控制日志级别

3. **多输出目标**：
   - 支持控制台输出
   - 支持文件输出
   - 可同时配置多个输出目标

4. **配置文件支持**：
   - 使用 TOML 格式配置文件（支持注释）
   - 可配置日志级别、输出目标等参数
   - 提供配置文件生成函数

5. **结构化日志**：
   - 支持结构化日志记录
   - 支持 span 跟踪请求处理过程

## 依赖说明

- [log](https://crates.io/crates/log) - Rust 日志门面库
- [tracing](https://crates.io/crates/tracing) - 结构化日志和诊断库
- [tracing-subscriber](https://crates.io/crates/tracing-subscriber) - tracing 的订阅器实现
- [serde](https://crates.io/crates/serde) - 序列化框架
- [toml](https://crates.io/crates/toml) - TOML 格式解析库

## 配置文件说明

项目使用 TOML 格式的配置文件，支持注释，配置项包括：

```toml
# 日志级别: trace, debug, info, warn, error
level = "info"

# 是否输出到控制台
console_output = true

# 日志文件路径（可选，不设置则不输出到文件）
file_path = "logs/app.log"

# 是否在控制台输出中使用 ANSI 颜色
ansi_colors = true
```

## 运行示例

通过测试用例演示各种日志功能：

```bash
# 运行所有测试
cargo test -p log_demo

# 运行特定测试
cargo test -p log_demo test_log_tracing_integration
```

## 主要测试用例

1. `test_log_tracing_integration` - 测试 log 和 tracing 集成
2. `test_log_levels` - 测试日志级别控制
3. `test_filters` - 测试环境变量过滤器
4. `test_file_output` - 测试文件输出功能
5. `test_file_output_with_levels` - 测试不同级别的文件输出
6. `test_config_file_loading` - 测试配置文件加载
7. `test_generate_default_config` - 测试默认配置生成
8. `test_write_default_config_file` - 测试配置文件写入

## 学习建议

1. 首先理解 `log` 和 `tracing` 两个库的区别和联系
2. 学习如何通过配置文件控制日志行为
3. 掌握结构化日志的使用方法
4. 了解如何在实际项目中应用这些日志技术