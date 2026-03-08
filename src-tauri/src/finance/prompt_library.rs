use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct FinancePrompt {
    pub key: String,
    pub zh: String,
    pub en: String,
}

pub fn get_all_prompts() -> Vec<FinancePrompt> {
    vec![
        FinancePrompt { key: "month_end_close".into(), zh: "执行月末结账流程：1) 检查所有科目余额是否为零或正数；2) 计算本月合计行；3) 将本月数据复制到历史归档表；4) 清空当月数据区域准备下月录入。".into(), en: "Execute month-end closing: verify balances, calculate totals, archive to history sheet, clear current period.".into() },
        FinancePrompt { key: "budget_variance".into(), zh: "进行预算执行分析：在C列计算差异额（实际-预算），在D列计算差异率（差异/预算*100%），对差异率超过±10%的行用红色标注。".into(), en: "Budget variance analysis: compute variance amount and percentage, highlight rows exceeding ±10%.".into() },
        FinancePrompt { key: "ap_aging".into(), zh: "生成应付账款账龄报告：按供应商分组，统计0-30天、31-60天、61-90天、90天以上的未付款金额。".into(), en: "Generate AP aging report: group by vendor, bucket by 0-30, 31-60, 61-90, 90+ days.".into() },
        FinancePrompt { key: "cash_flow".into(), zh: "生成现金流量表：将收入类科目汇总为经营活动现金流入，将支出类科目汇总为经营活动现金流出，计算净现金流量。".into(), en: "Generate cash flow statement: aggregate revenue accounts as operating inflows, expense accounts as outflows.".into() },
        FinancePrompt { key: "depreciation".into(), zh: "计算固定资产折旧：根据资产原值、使用年限和残值率，使用直线法计算月折旧额，填入本期折旧列。".into(), en: "Calculate fixed asset depreciation using straight-line method.".into() },
    ]
}

pub fn get_glossary() -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert("资产负债表".into(), "Balance Sheet".into());
    m.insert("利润表".into(), "Income Statement / P&L".into());
    m.insert("现金流量表".into(), "Cash Flow Statement".into());
    m.insert("应收账款".into(), "Accounts Receivable (AR)".into());
    m.insert("应付账款".into(), "Accounts Payable (AP)".into());
    m.insert("存货".into(), "Inventory".into());
    m.insert("主营业务收入".into(), "Main Business Revenue".into());
    m.insert("营业成本".into(), "Cost of Goods Sold (COGS)".into());
    m.insert("净利润".into(), "Net Profit".into());
    m.insert("增值税".into(), "VAT".into());
    m
}
