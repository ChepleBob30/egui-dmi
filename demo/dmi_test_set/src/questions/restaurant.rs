//! 2.0.1 饭店服务训练题：从四个下拉与三个复选框里挑选一餐。
//! 2.0.1 Restaurant training: pick a meal from five selects and three checkboxes.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMICheckbox, DMILabel, DMISelect};

/// 成功提示使用的绿色。 / Green used by the success message.
const SUCCESS_COLOR: egui::Color32 = egui::Color32::from_rgb(46, 125, 50);

/// 一种菜品。 / One dish.
struct Dish {
    /// 所属风味。 / Cuisine.
    cuisine: &'static str,
    /// 品类：主食、菜品、小吃、饮料。 / Category.
    category: &'static str,
    /// 品类内的子组。 / Subgroup inside the category.
    group: &'static str,
    /// 菜名。 / Dish name.
    name: &'static str,
    /// 价格。 / Price.
    price: u32,
}

impl std::fmt::Display for Dish {
    /// 下拉里显示的完整文字。 / Full option text shown in the select.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}·{}·{} {}¥",
            self.cuisine, self.group, self.name, self.price
        )
    }
}

/// 计划文档 2.0.1 的全部菜品。 / Every dish from plan section 2.0.1.
static DISHES: [Dish; 120] = [
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "米饭类",
        name: "扬州炒饭",
        price: 25,
    },
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "米饭类",
        name: "白米饭",
        price: 3,
    },
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "面食类",
        name: "红烧牛肉面",
        price: 28,
    },
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "面食类",
        name: "炸酱面",
        price: 22,
    },
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "粗粮类",
        name: "蒸红薯",
        price: 8,
    },
    Dish {
        cuisine: "中式简餐",
        category: "主食",
        group: "粗粮类",
        name: "煮玉米",
        price: 6,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "禽肉类",
        name: "宫保鸡丁",
        price: 32,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "禽肉类",
        name: "黄焖鸡",
        price: 35,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "畜肉类",
        name: "鱼香肉丝",
        price: 30,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "畜肉类",
        name: "红烧排骨",
        price: 45,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "素菜类",
        name: "地三鲜",
        price: 26,
    },
    Dish {
        cuisine: "中式简餐",
        category: "菜品",
        group: "素菜类",
        name: "蒜蓉炒时蔬",
        price: 20,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "油炸类",
        name: "炸春卷",
        price: 15,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "油炸类",
        name: "炸酥肉",
        price: 22,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "蒸煮类",
        name: "小笼包",
        price: 18,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "蒸煮类",
        name: "蒸饺",
        price: 16,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "凉拌类",
        name: "拍黄瓜",
        price: 12,
    },
    Dish {
        cuisine: "中式简餐",
        category: "小吃",
        group: "凉拌类",
        name: "凉拌木耳",
        price: 14,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "碳酸类",
        name: "可口可乐",
        price: 5,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "碳酸类",
        name: "雪碧",
        price: 5,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "茶饮类",
        name: "冰红茶",
        price: 6,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "茶饮类",
        name: "茉莉花茶",
        price: 6,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "果汁类",
        name: "鲜榨橙汁",
        price: 18,
    },
    Dish {
        cuisine: "中式简餐",
        category: "饮料",
        group: "果汁类",
        name: "酸梅汤",
        price: 10,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "寿司类",
        name: "三文鱼寿司",
        price: 38,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "寿司类",
        name: "加州卷",
        price: 28,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "拉面类",
        name: "豚骨拉面",
        price: 42,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "拉面类",
        name: "味噌拉面",
        price: 38,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "盖饭类",
        name: "鳗鱼饭",
        price: 58,
    },
    Dish {
        cuisine: "日式料理",
        category: "主食",
        group: "盖饭类",
        name: "照烧鸡排饭",
        price: 36,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "刺身类",
        name: "甜虾刺身",
        price: 45,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "刺身类",
        name: "北极贝刺身",
        price: 42,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "烤物类",
        name: "烤秋刀鱼",
        price: 35,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "烤物类",
        name: "烤青花鱼",
        price: 38,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "煮物类",
        name: "日式关东煮",
        price: 25,
    },
    Dish {
        cuisine: "日式料理",
        category: "菜品",
        group: "煮物类",
        name: "茶碗蒸",
        price: 15,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "天妇罗类",
        name: "蔬菜天妇罗",
        price: 22,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "天妇罗类",
        name: "炸虾天妇罗",
        price: 30,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "小食类",
        name: "枝豆",
        price: 12,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "小食类",
        name: "玉子烧",
        price: 18,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "沙拉类",
        name: "蟹柳沙拉",
        price: 20,
    },
    Dish {
        cuisine: "日式料理",
        category: "小吃",
        group: "沙拉类",
        name: "海藻沙拉",
        price: 18,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "酒水类",
        name: "冷清酒",
        price: 45,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "酒水类",
        name: "梅子酒",
        price: 38,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "汽水类",
        name: "波子汽水",
        price: 15,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "汽水类",
        name: "可尔必思",
        price: 18,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "茶饮类",
        name: "大麦茶",
        price: 8,
    },
    Dish {
        cuisine: "日式料理",
        category: "饮料",
        group: "茶饮类",
        name: "抹茶",
        price: 15,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "汉堡类",
        name: "牛肉芝士堡",
        price: 32,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "汉堡类",
        name: "香辣鸡腿堡",
        price: 26,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "披萨类",
        name: "夏威夷披萨",
        price: 25,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "披萨类",
        name: "培根蘑菇披萨",
        price: 28,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "意面类",
        name: "经典肉酱意面",
        price: 35,
    },
    Dish {
        cuisine: "西式快餐",
        category: "主食",
        group: "意面类",
        name: "奶油培根意面",
        price: 38,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "扒类",
        name: "黑椒牛排",
        price: 68,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "扒类",
        name: "香煎鸡胸肉",
        price: 38,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "沙拉类",
        name: "凯撒沙拉",
        price: 28,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "沙拉类",
        name: "田园蔬菜沙拉",
        price: 22,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "拼盘类",
        name: "炸鸡翅",
        price: 25,
    },
    Dish {
        cuisine: "西式快餐",
        category: "菜品",
        group: "拼盘类",
        name: "烤猪肋排",
        price: 58,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "炸物类",
        name: "薯条",
        price: 12,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "炸物类",
        name: "洋葱圈",
        price: 15,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "烘焙类",
        name: "蒜香面包",
        price: 10,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "烘焙类",
        name: "葡式蛋挞",
        price: 8,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "奶酪类",
        name: "芝士条",
        price: 18,
    },
    Dish {
        cuisine: "西式快餐",
        category: "小吃",
        group: "奶酪类",
        name: "马苏里拉奶酪棒",
        price: 20,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "碳酸类",
        name: "百事可乐",
        price: 8,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "碳酸类",
        name: "七喜",
        price: 8,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "咖啡类",
        name: "美式咖啡",
        price: 15,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "咖啡类",
        name: "拿铁",
        price: 20,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "果茶类",
        name: "柠檬红茶",
        price: 12,
    },
    Dish {
        cuisine: "西式快餐",
        category: "饮料",
        group: "果茶类",
        name: "蜜桃乌龙茶",
        price: 15,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "拌饭类",
        name: "石锅拌饭",
        price: 35,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "拌饭类",
        name: "金枪鱼拌饭",
        price: 38,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "面食类",
        name: "韩式冷面",
        price: 30,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "面食类",
        name: "韩式拉面",
        price: 25,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "饭团类",
        name: "紫菜包饭",
        price: 18,
    },
    Dish {
        cuisine: "韩式风味",
        category: "主食",
        group: "饭团类",
        name: "牛肉海苔饭团",
        price: 22,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "烤肉类",
        name: "烤五花肉",
        price: 55,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "烤肉类",
        name: "烤牛舌",
        price: 68,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "汤锅类",
        name: "部队锅",
        price: 78,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "汤锅类",
        name: "大酱汤",
        price: 32,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "炒菜类",
        name: "辣炒年糕",
        price: 28,
    },
    Dish {
        cuisine: "韩式风味",
        category: "菜品",
        group: "炒菜类",
        name: "辣白菜炒五花肉",
        price: 45,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "煎饼类",
        name: "海鲜葱饼",
        price: 28,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "煎饼类",
        name: "泡菜煎饼",
        price: 22,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "炸物类",
        name: "韩式炸鸡",
        price: 38,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "炸物类",
        name: "炸饺子",
        price: 15,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "小菜类",
        name: "辣白菜",
        price: 8,
    },
    Dish {
        cuisine: "韩式风味",
        category: "小吃",
        group: "小菜类",
        name: "腌萝卜",
        price: 6,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "酒水类",
        name: "真露烧酒",
        price: 35,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "酒水类",
        name: "韩国啤酒",
        price: 20,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "饮料类",
        name: "香蕉牛奶",
        price: 12,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "饮料类",
        name: "葡萄汁",
        price: 10,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "茶饮类",
        name: "大麦茶",
        price: 6,
    },
    Dish {
        cuisine: "韩式风味",
        category: "饮料",
        group: "茶饮类",
        name: "玉米须茶",
        price: 8,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "沙拉类",
        name: "鸡胸肉沙拉",
        price: 32,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "沙拉类",
        name: "金枪鱼沙拉",
        price: 35,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "三明治类",
        name: "全麦火腿三明治",
        price: 22,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "三明治类",
        name: "牛油果鸡蛋三明治",
        price: 28,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "谷物碗类",
        name: "藜麦鸡肉碗",
        price: 38,
    },
    Dish {
        cuisine: "健康轻食",
        category: "主食",
        group: "谷物碗类",
        name: "糙米牛肉碗",
        price: 42,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "高蛋白类",
        name: "水煮虾",
        price: 35,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "高蛋白类",
        name: "煎三文鱼",
        price: 58,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "低脂肉类",
        name: "黑椒牛柳",
        price: 48,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "低脂肉类",
        name: "香煎龙利鱼",
        price: 38,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "素食类",
        name: "烤时蔬",
        price: 18,
    },
    Dish {
        cuisine: "健康轻食",
        category: "菜品",
        group: "素食类",
        name: "香煎豆腐排",
        price: 22,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "坚果类",
        name: "混合坚果",
        price: 15,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "坚果类",
        name: "原味杏仁",
        price: 18,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "果干类",
        name: "蔓越莓干",
        price: 12,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "果干类",
        name: "无花果干",
        price: 15,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "低卡零食",
        name: "魔芋爽",
        price: 8,
    },
    Dish {
        cuisine: "健康轻食",
        category: "小吃",
        group: "低卡零食",
        name: "无糖酸奶",
        price: 12,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "鲜榨类",
        name: "鲜榨橙汁",
        price: 18,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "鲜榨类",
        name: "鲜榨西瓜汁",
        price: 15,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "无糖类",
        name: "无糖乌龙茶",
        price: 6,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "无糖类",
        name: "零度可乐",
        price: 6,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "植物奶类",
        name: "燕麦奶",
        price: 15,
    },
    Dish {
        cuisine: "健康轻食",
        category: "饮料",
        group: "植物奶类",
        name: "杏仁奶",
        price: 18,
    },
];

/// 按品类收集下拉候选。 / Collects select options for one category.
fn options_for(category: &str) -> Vec<String> {
    DISHES
        .iter()
        .filter(|dish| dish.category == category)
        .map(ToString::to_string)
        .collect()
}

/// 按显示文字找回菜品。 / Finds a dish by its display text.
fn dish_by_text(text: &str) -> Option<&'static Dish> {
    DISHES.iter().find(|dish| dish.to_string() == text)
}

/// 2.0.1 的绑定数据。 / Bound data of training question 2.0.1.
pub struct RestaurantTraining {
    /// 当前主食。 / Selected staple.
    staple: String,
    /// 当前菜品。 / Selected dish.
    dish: String,
    /// 当前小吃。 / Selected snack.
    snack: String,
    /// 当前饮料。 / Selected drink.
    drink: String,
    /// 主食候选。 / Staple options.
    staples: Vec<String>,
    /// 菜品候选。 / Dish options.
    dishes: Vec<String>,
    /// 小吃候选。 / Snack options.
    snacks: Vec<String>,
    /// 饮料候选。 / Drink options.
    drinks: Vec<String>,
    /// 少油少盐。 / Low oil and salt.
    low_oil: bool,
    /// 纸巾和湿巾。 / Tissues and wipes.
    tissues: bool,
    /// 打包带走。 / Takeaway.
    takeaway: bool,
    /// 结果提示。 / Result message.
    message: String,
    /// 是否已经满足要求。 / Whether every requirement is met.
    finished: bool,
}

impl RestaurantTraining {
    /// 建立初始选择与下拉候选。 / Builds initial choices and options.
    pub fn new() -> Self {
        let staples = options_for("主食");
        let dishes = options_for("菜品");
        let snacks = options_for("小吃");
        let drinks = options_for("饮料");
        Self {
            staple: staples[0].clone(),
            dish: dishes[0].clone(),
            snack: snacks[0].clone(),
            drink: drinks[0].clone(),
            staples,
            dishes,
            snacks,
            drinks,
            low_oil: false,
            tissues: false,
            takeaway: false,
            message: String::new(),
            finished: false,
        }
    }

    /// 检查顾客要求，返回第一个不满足项。 / Checks the requirements in order.
    fn evaluate(&self) -> Result<(), &'static str> {
        let mut cuisines = std::collections::BTreeSet::new();
        let mut total = 0;
        for text in [&self.staple, &self.dish, &self.snack, &self.drink] {
            let dish = dish_by_text(text).ok_or("菜品选择无效")?;
            cuisines.insert(dish.cuisine);
            total += dish.price;
        }
        if cuisines.len() < 3 {
            return Err("至少需要三种不同风味的菜");
        }
        if self.tissues {
            total += 1;
        }
        if self.takeaway {
            total += 2;
        }
        if !(45..=55).contains(&total) {
            return Err("总花费需要在45到55元之间");
        }
        if !self.low_oil || !self.tissues {
            return Err("请勾选少油少盐和提供纸巾湿巾");
        }
        Ok(())
    }

    /// 绘制一个下拉组。 / Draws one labeled select.
    fn select_row(
        ui: &mut egui::Ui,
        label: &str,
        name: &str,
        value: &mut String,
        options: &[String],
    ) {
        ui.label(format!("{label}　"));
        let _ = DMISelect::new(label, value, options)
            .individual_ids()
            .dmi_name(name)
            .show(ui);
    }
}

impl TestQuestion for RestaurantTraining {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.0.1 饭店服务（训练）"
    }

    /// 绘制四个下拉、复选框、顾客要求与确认按钮。
    /// Draws five selects, three checkboxes, the requirements and the button.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        Self::select_row(ui, "主食", "q2.0.1-1", &mut self.staple, &self.staples);
                        Self::select_row(ui, "菜品", "q2.0.1-2", &mut self.dish, &self.dishes);
                        Self::select_row(ui, "小吃", "q2.0.1-3", &mut self.snack, &self.snacks);
                        Self::select_row(ui, "饮料", "q2.0.1-4", &mut self.drink, &self.drinks);
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let _ = DMICheckbox::new(&mut self.low_oil, "少油少盐")
                        .dmi_name("q2.0.1-5")
                        .show(ui);
                    let _ = DMICheckbox::new(&mut self.tissues, "提供纸巾和湿巾")
                        .dmi_name("q2.0.1-6")
                        .show(ui);
                    let _ = DMICheckbox::new(&mut self.takeaway, "打包带走")
                        .dmi_name("q2.0.1-7")
                        .show(ui);
                });
                ui.add_space(8.0);
                DMILabel::body(
                    "你好，我有这些要求：\n1. 至少上三种不同风味的菜；\n2. 总花费在45～55¥之间；\n3. 少油少盐，提供纸巾和湿巾",
                )
                .dmi_name("q2.0.1-8")
                .show(ui);
                ui.add_space(8.0);
                let update = DMIButton::primary("确认")
                    .dmi_name("q2.0.1-9")
                    .show(ui);
                if update.clicked {
                    match self.evaluate() {
                        Ok(()) => {
                            self.message = "客户已满意".to_owned();
                            self.finished = true;
                        }
                        Err(text) => {
                            self.message = text.to_owned();
                        }
                    }
                }
                ui.vertical_centered(|ui| {
                    if self.finished {
                        DMILabel::body(&self.message)
                            .color(SUCCESS_COLOR)
                            .dmi_name("q2.0.1-10")
                            .show(ui);
                    } else {
                        DMILabel::body(&self.message)
                            .dmi_name("q2.0.1-10")
                            .show(ui);
                    }
                });
            });
    }

    /// 是否已经完成训练目标。 / Whether the training goal is met.
    fn finished(&self) -> bool {
        self.finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个品类都应有三十项候选。 / Every category has thirty options.
    #[test]
    fn every_category_has_thirty_options() {
        for category in ["主食", "菜品", "小吃", "饮料"] {
            assert_eq!(options_for(category).len(), 30, "{category}");
        }
    }

    /// 三种风味且总价合规时应通过。 / Three cuisines within budget pass.
    #[test]
    fn three_cuisines_within_budget_pass() {
        let mut question = RestaurantTraining::new();
        question.staple = "中式简餐·米饭类·白米饭 3¥".to_owned();
        question.dish = "日式料理·煮物类·茶碗蒸 15¥".to_owned();
        question.snack = "西式快餐·炸物类·薯条 12¥".to_owned();
        question.drink = "日式料理·茶饮类·抹茶 15¥".to_owned();
        question.low_oil = true;
        question.tissues = true;
        assert_eq!(question.evaluate(), Ok(()));
    }

    /// 只有两种风味时应给出第一种提示。 / Two cuisines fail on the first rule.
    #[test]
    fn two_cuisines_fail() {
        let question = RestaurantTraining::new();
        assert_eq!(question.evaluate(), Err("至少需要三种不同风味的菜"));
    }

    /// 总价超出范围时应提示价格。 / An out-of-range total reports the price rule.
    #[test]
    fn total_out_of_range_fails() {
        let mut question = RestaurantTraining::new();
        question.staple = "中式简餐·米饭类·白米饭 3¥".to_owned();
        question.dish = "日式料理·煮物类·茶碗蒸 15¥".to_owned();
        question.snack = "西式快餐·炸物类·薯条 12¥".to_owned();
        question.drink = "日式料理·茶饮类·大麦茶 8¥".to_owned();
        question.low_oil = true;
        question.tissues = true;
        assert_eq!(question.evaluate(), Err("总花费需要在45到55元之间"));
    }
}
