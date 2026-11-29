#!/usr/bin/env python3
"""DMI 矩阵驱动脚本：逐目标、逐参数、逐详细等级执行 查询-修改-复查。
预期规则来自 build_docs/blueprint/dmi_phase7.md 第 3、4 节。
第一条不匹配立即打印诊断并以退出码 1 停止。"""
import json
import os
import subprocess
import sys
import time

TIERS = ["simple", "standard", "complex"]
TIER_INDEX = {name: i for i, name in enumerate(TIERS)}

# 受理表：组件形态 -> 参数 -> (最低详细等级, 写入方式)。
# 表外参数一律 ARGUMENT_NOT_FOUND。
TABLES = {
    "button":   {"widget_text": (0, "override"), "enabled": (1, "override"),
                 "visible": (2, "override"), "clicked": (2, "trigger"),
                 "focused": (2, "override")},
    "label":    {"widget_text": (0, "override"), "enabled": (1, "override"),
                 "visible": (2, "override")},
    "field":    {"widget_text": (0, "binding"), "enabled": (1, "override"),
                 "visible": (2, "override"), "clicked": (2, "trigger"),
                 "focused": (2, "override"), "changed": (2, "trigger")},
    "checkbox": {"checked": (1, "binding"), "widget_text": (0, "override"),
                 "enabled": (1, "override"), "visible": (2, "override"),
                 "clicked": (2, "trigger"), "focused": (2, "override"),
                 "changed": (2, "trigger")},
    "radio":    {"selected": (1, "override"), "widget_text": (0, "override"),
                 "enabled": (1, "override"), "visible": (2, "override"),
                 "clicked": (2, "trigger"), "focused": (2, "override"),
                 "changed": (2, "trigger")},
    "member":   {"widget_text": (0, "override"), "clicked": (2, "trigger"),
                 "focused": (2, "override"), "changed": (2, "trigger")},
    "group":    {"current": (1, "binding"), "enabled": (1, "override"),
                 "visible": (2, "override")},
    "select":   {"current": (1, "binding"), "enabled": (1, "override"),
                 "visible": (2, "override"), "clicked": (2, "trigger"),
                 "focused": (2, "override"), "changed": (2, "trigger")},
    "option":   {"widget_text": (0, "override"), "enabled": (1, "override"),
                 "visible": (2, "override"), "clicked": (2, "trigger"),
                 "changed": (2, "trigger")},
    "header":   {"widget_text": (0, "override")},
    "slider":   {"value": (1, "binding"), "widget_text": (0, "override"),
                 "enabled": (1, "override"), "visible": (2, "override"),
                 "clicked": (2, "trigger"), "focused": (2, "override"),
                 "changed": (2, "trigger")},
}

# 全部待测参数（16 项），拒绝项也占一格。
PARAMS = ["widget_name", "widget_type", "widget_text", "enabled", "checked",
          "selected", "current", "options", "value", "minimum", "maximum",
          "clicked", "focused", "changed", "rect", "visible"]

# 各输出字段首次出现的详细等级。
FIELD_TIER = {"widget_name": 0, "widget_type": 0, "widget_text": 0,
              "enabled": 1, "checked": 1, "selected": 1, "current": 1,
              "options": 1, "value": 1, "minimum": 1, "maximum": 1,
              "clicked": 2, "focused": 2, "changed": 2, "rect": 2, "visible": 2}

# 每种形态在 standard 档应出现的类型专属字段集合。
STD_FIELDS = {"button": set(), "label": set(), "field": set(),
              "checkbox": {"checked"}, "radio": {"selected"}, "member": set(),
              "group": {"current", "options"}, "select": {"current", "options"},
              "option": set(), "header": set(),
              "slider": {"value", "minimum", "maximum"}}

STEP = [0]


class Driver:
    def __init__(self, app_path):
        self.proc = subprocess.Popen([app_path], stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, text=True, bufsize=1)

    def call(self, cmd, expect_close=True):
        STEP[0] += 1
        line_in = json.dumps(cmd, ensure_ascii=False)
        self.proc.stdin.write(line_in + "\n")
        self.proc.stdin.flush()
        line_out = self.proc.stdout.readline()
        if not line_out:
            self.fail(cmd, {"raw": "<应用已退出>"}, {"note": "应用退出"})
        return json.loads(line_out)

    def check(self, target, tier):
        return self.call({"request_type": "OBSERVATION",
                          "interface": "check_widget_status",
                          "target_id": target, "complexity": tier})

    def fail(self, cmd, actual, expect):
        print("=" * 72)
        print(f"步骤 {STEP[0]} 不匹配")
        print("命令   :", json.dumps(cmd, ensure_ascii=False))
        print("实际   :", json.dumps(actual, ensure_ascii=False))
        print("预期   :", json.dumps(expect, ensure_ascii=False))
        print("=" * 72)
        self.stop()
        sys.exit(1)

    def stop(self):
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        self.proc.terminate()

    # ---------- 断言辅助 ----------
    def expect_check_shape(self, target, rec, tier):
        resp = self.check(target, tier)
        if resp.get("result") != "OK":
            self.fail({"check": target, "tier": tier}, resp, {"result": "OK"})
        level = TIER_INDEX[tier]
        keys = set(resp)
        base = {"result", "widget_name", "widget_type", "widget_text"}
        want = set(base)
        if level >= 1:
            want.add("enabled")
            want |= STD_FIELDS[rec["cls"]]
        if level >= 2:
            want |= {"clicked", "focused", "changed", "rect", "visible"}
        if keys != want:
            self.fail({"check": target, "tier": tier}, sorted(keys), sorted(want))
        return resp

    def expect_fail(self, cmd, resp, tier, code):
        level = TIER_INDEX[tier]
        want = {"result", "reason", "error_code"} | ({"suggestion"} if level >= 2 else set())
        if resp.get("result") != "FAILED" or (set(resp) if level >= 1 else set(resp)) != (want if level >= 1 else {"result"}):
            self.fail(cmd, resp, {"result": "FAILED", "shape": sorted(want), "code": code})
        if level >= 1 and resp.get("error_code") != code:
            self.fail(cmd, resp, {"error_code": code})

    def expect_ok(self, cmd, resp, tier):
        if resp.get("result") != "OK":
            self.fail(cmd, resp, {"result": "OK"})
        if tier != "simple" and set(resp) != {"result"}:
            self.fail(cmd, resp, {"result": "OK", "shape": ["result"]})

    def sample(self, rec, param):
        name = rec["name"]
        return {"widget_text": "矩阵文本", "enabled": False, "visible": False,
                "focused": True, "clicked": True, "changed": True,
                "checked": False, "selected": True, "value": 66.0,
                "current": {"matrix_group": "高画质", "matrix_flat": "深色",
                            "matrix_plain": "极速", "matrix_grouped": "柔和"}.get(name),
                # 只读与不存在参数的占位值（预期本就是拒绝）。
                }.get(param, "占位")

    def effect_assert(self, rec, param, mode, targets, base_text):
        """受理步骤的复查：字段值、一次性复位与观察点联动。"""
        cls, tid, name = rec["cls"], rec["id"], rec["name"]
        if mode == "trigger":
            # 触发当帧复查可能仍带 true（同帧读取），等三帧再断言复位。
            # A same-frame recheck can still see the trigger; wait it out.
            time.sleep(0.1)
            cmd = {"target": tid, "param": param, "expect": "复位为 false"}
            resp = self.check(tid, "complex")
            if resp.get(param) is not False:
                self.fail(cmd, resp.get(param), False)
            if cls == "button" and param == "clicked":
                eff = self.check(targets["matrix_effect"]["id"], "simple")
                if eff.get("widget_text") != "按钮被点击":
                    self.fail({"effect": "button clicked"}, eff, {"widget_text": "按钮被点击"})
            if cls == "member" and param == "clicked":
                grp = self.check(targets["matrix_group"]["id"], "standard")
                text = name[len("matrix_group_"):]
                if grp.get("current") != text:
                    self.fail({"effect": "member clicked", "expect text": text}, grp.get("current"), text)
            if cls == "option" and param == "clicked":
                top = "matrix_flat" if name.startswith("matrix_flat_") else "matrix_grouped"
                text = name.rsplit("_", 1)[-1]
                sel = self.check(targets[top]["id"], "standard")
                if sel.get("current") != text:
                    self.fail({"effect": "option clicked", "expect text": text}, sel.get("current"), text)
            if cls == "radio" and param == "clicked":
                rd = self.check(tid, "standard")
                if rd.get("selected") is not True:
                    self.fail({"effect": "radio clicked"}, rd.get("selected"), True)
            if cls == "field" and param == "clicked":
                fd = self.check(tid, "complex")
                if fd.get("focused") is not True:
                    self.fail({"effect": "field clicked focuses"}, fd.get("focused"), True)
            if cls == "slider" and param == "clicked":
                sl = self.check(tid, "complex")
                if sl.get("focused") is not True:
                    self.fail({"effect": "slider clicked focuses"}, sl.get("focused"), True)
            return
        value = self.sample(rec, param)
        field_tier = TIERS[FIELD_TIER[param]]
        # 覆盖写入在下一帧的绘制与汇总里体现，复查前先落一帧。
        # Overrides surface on the next drawn frame; settle before recheck.
        time.sleep(0.05)
        resp = self.check(tid, field_tier)
        want = value
        if cls == "option" and param == "visible":
            want = False  # 弹出层收起时子项可见性仍为 false
        if resp.get(param) != want:
            self.fail({"recheck": tid, "param": param, "tier": field_tier},
                      resp.get(param), want)
        # 撤销覆盖，避免污染后续步骤；文本恢复为声明值。
        if param == "widget_text":
            undo = {"request_type": "STATE", "interface": "change_widget_status",
                    "target_id": tid, "complexity": "simple",
                    "widget_text": base_text}
            self.expect_ok(undo, self.call(undo), "simple")
        elif param in ("enabled", "visible", "selected", "checked"):
            undo = {"request_type": "STATE", "interface": "change_widget_status",
                    "target_id": tid, "complexity": "standard" if param != "visible" else "complex",
                    param: True}
            self.expect_ok(undo, self.call(undo), undo["complexity"])
        elif param == "focused":
            undo = {"request_type": "STATE", "interface": "change_widget_status",
                    "target_id": tid, "complexity": "complex", "focused": False}
            self.expect_ok(undo, self.call(undo), "complex")

    def run_target(self, rec, targets):
        tid = rec["id"]
        base_text = self.expect_check_shape(tid, rec, "simple").get("widget_text")
        for tier in TIERS:
            for param in PARAMS:
                self.expect_check_shape(tid, rec, tier)
                spec = TABLES[rec["cls"]].get(param)
                cmd = {"request_type": "STATE", "interface": "change_widget_status",
                       "target_id": tid, "complexity": tier}
                cmd[param] = self.sample(rec, param)
                resp = self.call(cmd)
                if spec is None:
                    self.expect_fail(cmd, resp, tier, "ARGUMENT_NOT_FOUND")
                    self.expect_check_shape(tid, rec, tier)
                    continue
                min_level, mode = spec
                if TIER_INDEX[tier] < min_level:
                    self.expect_fail(cmd, resp, tier, "STATE_DENIED")
                    self.expect_check_shape(tid, rec, tier)
                    continue
                self.expect_ok(cmd, resp, tier)
                if mode == "trigger" and self.sample(rec, param) is False:
                    continue  # clicked/changed 只测 true
                self.effect_assert(rec, param, mode, targets, base_text)
                # 下拉父编号点选会切换弹出层：立刻再点一次复位。
                if mode == "trigger" and param == "clicked" and rec["cls"] == "select":
                    again = dict(cmd)
                    self.expect_ok(again, self.call(again), tier)

    def extras(self, targets):
        """附加抽查：空参数、未知编号、类型反例、无子编号、已删参数、ACCESS。"""
        ok = {"request_type": "STATE", "interface": "change_widget_status",
              "target_id": targets["matrix_button"]["id"], "complexity": "standard"}
        self.expect_ok(ok, self.call(ok), "standard")
        ghost = {"request_type": "OBSERVATION", "interface": "check_widget_status",
                 "target_id": 999, "complexity": "standard"}
        self.expect_fail(ghost, self.call(ghost), "standard", "TARGET_ID_INVALID")
        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": targets["matrix_check"]["id"], "complexity": "standard",
               "checked": "yes"}
        self.expect_fail(bad, self.call(bad), "standard", "ARGUMENT_INVALID")
        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": targets["matrix_group"]["id"], "complexity": "standard",
               "current": "不存在"}
        self.expect_fail(bad, self.call(bad), "standard", "ARGUMENT_INVALID")
        for removed in ("widget_function", "hovered", "pressed"):
            bad = {"request_type": "STATE", "interface": "change_widget_status",
                   "target_id": targets["matrix_button"]["id"], "complexity": "complex",
                   removed: True}
            self.expect_fail(bad, self.call(bad), "complex", "ARGUMENT_NOT_FOUND")
        child = {"request_type": "OBSERVATION", "interface": "check_widget_status",
                 "target_id": "8.1", "complexity": "simple"}
        self.expect_fail(child, self.call(child), "simple", "TARGET_ID_INVALID")
        # 9.1.2 = 画面组的第二个选项"柔和"：从收起状态逐层左键触及并点选。
        # 9.1.2 is option 柔和: reach it from a closed popup and pick it.
        acc = {"request_type": "ACCESS", "interface": "check_widget_status",
               "target_id": "9.1.2", "complexity": "complex"}
        resp = self.call(acc)
        if resp.get("result") != "OK" or resp.get("widget_name") != "matrix_grouped_画面_柔和":
            self.fail(acc, resp, {"result": "OK", "widget_name": "matrix_grouped_画面_柔和"})
        if resp.get("visible") is not True or resp.get("widget_type") != "select":
            self.fail(acc, resp, {"visible": True, "widget_type": "select"})
        grp = self.check(targets["matrix_grouped"]["id"], "standard")
        if grp.get("current") != "柔和":
            self.fail({"access effect": "9.1.2"}, grp.get("current"), "柔和")
        greet = {"request_type": "OBSERVATION", "interface": "greet",
                 "target_id": 0, "complexity": "standard"}
        resp = self.call(greet)
        if resp.get("project_name") != "egui-dmi":
            self.fail(greet, resp, {"project_name": "egui-dmi"})

    def run(self):
        list_cmd = {"request_type": "OBSERVATION", "interface": "list_widgets",
                    "target_id": 0, "complexity": "standard"}
        records = self.call(list_cmd)
        if records.get("result") != "OK":
            self.fail(list_cmd, records, {"result": "OK"})
        targets = {}
        parsed = []
        for item in records["widgets"]:
            cls = classify(item)
            item = dict(item, cls=cls)
            parsed.append(item)
            targets[item["name"]] = item
        # 目标按编号字典序稳定遍历（父在前，子在后）。
        for rec in parsed:
            self.run_target(rec, targets)
        self.extras(targets)
        print(f"矩阵全部通过：{len(parsed)} 个目标 × {len(PARAMS)} 个参数 × 3 个详细等级")
        self.stop()


def classify(rec):
    name, kind, parent = rec["name"], rec["type"], rec["parent"]
    if kind == "button":
        return "button"
    if kind == "label":
        return "label"
    if kind == "text_input":
        return "field"
    if kind == "checkbox":
        return "checkbox"
    if kind == "slider":
        return "slider"
    if kind == "radio":
        if name == "matrix_radio":
            return "radio"
        if name == "matrix_group":
            return "group"
        return "member"
    if kind == "select":
        if parent == "0":
            return "select"
        if rec["id"].count(".") == 1 and name.startswith("matrix_grouped_"):
            return "header"
        return "option"
    raise RuntimeError("未知类型 " + json.dumps(rec, ensure_ascii=False))


if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    app = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, "..", "..", "target", "debug", "dmi-matrix")
    Driver(os.path.abspath(app)).run()
