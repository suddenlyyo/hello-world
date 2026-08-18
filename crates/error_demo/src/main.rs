//! 错误处理生态示例：thiserror + anyhow
//!
//! Rust 错误处理的生态标准组合：
//!
//! | 库 | 定位 | 适用场景 | 核心能力 |
//! |----|------|---------|---------|
//! | thiserror | 定义错误 | 库（library）、需要精确匹配错误的业务层 | 派生宏自动实现 Display/Error/From |
//! | anyhow | 传播错误 | 应用（binary）、不需要精确匹配错误的上层 | context 上下文链、错误堆栈、downcast |
//! | std | 手写实现 | 简单场景或学习原理 | 手动实现 Display + std::error::Error |
//!
//! 经验法则：
//! - 库代码用 thiserror：调用方可以 match 你的错误变体
//! - 应用代码用 anyhow：main/命令层只关心"失败原因链"，用 `?` 一路向上抛
//! - 两者协作：库返回 thiserror 定义的类型，应用入口用 anyhow 接收并附加 context

use anyhow::Context;
use std::fmt;

// ============================================================
// 第一部分：thiserror —— 用派生宏定义错误
// ============================================================

/// 数据解析领域的错误类型
///
/// thiserror 的核心价值：
/// 1. #[error("...")] 自动实现 Display
/// 2. #[from] 自动实现 From，让 `?` 能自动转换底层错误
/// 3. 自动实现 std::error::Error，并正确建立 source 错误链
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// 普通变体：#[error] 定义 Display 输出，支持格式化占位
    #[error("输入为空")]
    EmptyInput,

    /// 携带数据的变体：占位符 {0} 引用元组字段
    #[error("数字格式错误: {0}")]
    InvalidNumber(#[from] std::num::ParseIntError),

    /// 多字段变体：可以用命名字段占位
    #[error("数值 {value} 超出范围 [{min}, {max}]")]
    OutOfRange { value: i64, min: i64, max: i64 },

    /// #[from] 让 std::io::Error 可以用 `?` 直接转为 ParseError
    #[error("IO 操作失败: {0}")]
    Io(#[from] std::io::Error),
}

/// 解析一个带范围的整数
fn parse_score(input: &str) -> Result<u32, ParseError> {
    let value: i64 = input.trim().parse()?; // ParseIntError 经 #[from] 自动转换
    if !(0..=100).contains(&value) {
        return Err(ParseError::OutOfRange { value, min: 0, max: 100 });
    }
    Ok(value as u32)
}

// ============================================================
// 第二部分：anyhow —— 应用层错误传播
// ============================================================

/// 读取并解析"分数文件"：每一行一个分数
///
/// 返回 anyhow::Result<T> 即 Result<T, anyhow::Error>：
/// - 任何实现了 std::error::Error 的错误都能用 `?` 装入
///- .context() 为错误附加人话上下文，形成因果链
fn read_scores(path: &str) -> anyhow::Result<Vec<u32>> {
    let content = std::fs::read_to_string(path).with_context(|| format!("读取文件失败: {path}"))?;
    let mut scores = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let score = parse_score(line).with_context(|| format!("第 {} 行解析失败", idx + 1))?;
        scores.push(score);
    }
    Ok(scores)
}

// ============================================================
// 第三部分：手写实现（对照理解 thiserror 生成了什么）
// ============================================================

/// 手动实现的错误类型，等价于 thiserror 做的事情
#[derive(Debug)]
pub struct ManualError {
    message: String,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl ManualError {
    pub fn new(message: impl Into<String>) -> Self {
        ManualError { message: message.into(), source: None }
    }
}

impl fmt::Display for ManualError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ManualError {
    // source 用于构建错误链，打印时可以逐层追溯根因
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.as_deref().map(|e| e as _)
    }
}

fn main() {
    println!("Rust 错误处理生态示例（thiserror + anyhow）");
    println!("使用 cargo test -p error_demo 运行全部测试");
}

#[cfg(test)]
mod tests {
    use super::*;
    // 导入 Error trait 以调用其 source() 方法（与 ManualError 的 source 字段区分）
    use std::error::Error;

    #[test]
    fn test_thiserror_ok() {
        assert_eq!(parse_score(" 88 ").unwrap(), 88);
    }

    #[test]
    fn test_thiserror_display() {
        let err = parse_score("999").unwrap_err();
        // Display 输出由 #[error("...")] 生成
        assert_eq!(err.to_string(), "数值 999 超出范围 [0, 100]");
    }

    #[test]
    fn test_thiserror_from_int_error() {
        let err = parse_score("abc").unwrap_err();
        // ParseIntError 经 #[from] 转入，且构成错误链的 source
        assert!(matches!(err, ParseError::InvalidNumber(_)));
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_matching() {
        // thiserror 的优势：调用方可以精确 match 变体做分支处理
        match parse_score("") {
            Err(ParseError::InvalidNumber(e)) => {
                assert_eq!(e.to_string(), "cannot parse integer from empty string");
            },
            other => panic!("预期 InvalidNumber，实际: {other:?}"),
        }
    }

    #[test]
    fn test_anyhow_context_chain() {
        let err = read_scores("不存在的文件.txt").unwrap_err();
        // context 形成因果链：读取文件失败 -> std::io::Error
        assert!(err.to_string().contains("读取文件失败"));
        assert!(err.root_cause().to_string().contains("No such file"));
    }

    #[test]
    fn test_anyhow_downcast() {
        let err = read_scores("不存在的文件.txt").unwrap_err();
        // anyhow::Error 支持动态 downcast 回原始错误类型
        assert!(err.downcast_ref::<std::io::Error>().is_some());
    }

    #[test]
    fn test_manual_error_source_chain() {
        let root = std::io::Error::new(std::io::ErrorKind::NotFound, "文件不存在");
        let err = ManualError {
            message: "外层错误".to_string(),
            source: Some(Box::new(root)),
        };
        assert_eq!(err.to_string(), "外层错误");
        assert!(err.source().is_some());
    }
}
