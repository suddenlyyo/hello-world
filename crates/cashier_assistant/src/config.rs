use serde_derive::Deserialize;

// `derive` 属性会自动创建所需的实现，使这个 `struct` 能使用 `fmt::Debug` 打印。
#[derive(Deserialize, Debug)]
pub(crate) struct ConfigInfo {
    ///应用场景 1、窗口 2自助机
    application_scenarios: String,
    ///第三方pos商提供的dll配置
    pos_dll: String,
    ///是否是无卡无密退费 0 是 1 否
    is_no_card_no_secret: String,
    ///是否是银联商务pos新机器
    is_chinaums_machine_type: String,
    ///收银台支付提示语
    auth_hints: String,
    /// 支持确认方式串
    auth_modes: String,
    /// 医保系统码
    chs_sys_code: String,
    /// 默认机构ID
    def_org_id: String,
    err_code: i64,
    err_msg: String,
    ///业务系统ID
    his_sys_id: String,
    /// 策略编号
    ploy_code: String,
    /// 统一支付平台地址
    gateway_url: String,
    /// 应用ID
    app_id: String,
    /// 密钥
    app_key: String,
    ///收费柜台配置列表
    counter_list: Vec<CounterItem>,
}
impl ConfigInfo{

}
///收费柜台配置
#[derive(Deserialize, Debug)]
struct CounterItem {
    /// 商户配置
    mch_config: String,
    /// 序号
    seq_no: i64,
    /// 系统编码，系统实现时对支付柜台系统统一编码
    counter_sys_code: String,
    /// 支付平台系统，1-微信支付平台，2-支付宝支付平台，3-银联云闪付平台，6-银商支付系统，8-新利支付系统,9-联迪支付
    pay_plats: String,
    /// 柜台编码
    counter_code: String,
    /// 柜台名称
    counter_name: String,
    ///商户配置列表
    mch_config_item_list: Vec<MchConfigItem>,
}
///商户配置
#[derive(Deserialize, Debug)]
struct MchConfigItem {
    app_id: String,
    app_key: String,
    secret: String,
    pay_url: String,
    pay_mode: String,
    mch_no: String,
    plat_code: String,
    src_id: String,
    terminal_no: String,
    time_out: String,
}
