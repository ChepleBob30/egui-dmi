#!/usr/bin/env python3
"""DMI 矩阵驱动脚本：逐目标、逐参数、逐详细等级执行 查询-修改-复查。
预期规则来自 build_docs/blueprint/dmi_supplement_phase1.md。
第一条不匹配立即打印诊断并以退出码 1 停止。"""
import json
import os
import subprocess
import sys
import time

TIERS = ["simple", "standard", "complex"]
TIER_INDEX = {name: i for i, name in enumerate(TIERS)}

# 受理表：组件形态 -> 参数 -> 写入方式（override / binding / trigger）。
# 表外参数一律 ARGUMENT_NOT_FOUND；详细等级不再限制写入。
TABLES = {
    "button":   {"widget_text": "override", "enabled": "override",
                 "visible": "override", "clicked": "trigger",
                 "focused": "override"},
    "label":    {"widget_text": "override", "enabled": "override",
                 "visible": "override"},
    "field":    {"widget_text": "binding", "enabled": "override",
                 "visible": "override", "clicked": "trigger",
                 "focused": "override", "changed": "trigger"},
    "checkbox": {"checked": "binding", "widget_text": "override",
                 "enabled": "override", "visible": "override",
                 "clicked": "trigger", "focused": "override",
                 "changed": "trigger"},
    "radio":    {"selected": "override", "widget_text": "override",
                 "enabled": "override", "visible": "override",
                 "clicked": "trigger", "focused": "override",
                 "changed": "trigger"},
    "member":   {"widget_text": "override", "clicked": "trigger",
                 "focused": "override", "changed": "trigger"},
    "group":    {"current": "binding", "enabled": "override",
                 "visible": "override"},
    "select":   {"current": "binding", "enabled": "override",
                 "visible": "override", "clicked": "trigger",
                 "focused": "override", "changed": "trigger"},
    "option":   {"widget_text": "override", "enabled": "override",
                 "visible": "override", "clicked": "trigger",
                 "changed": "trigger"},
    "header":   {"widget_text": "override"},
    "slider":   {"value": "binding", "widget_text": "override",
                 "enabled": "override", "visible": "override",
                 "clicked": "trigger", "focused": "override",
                 "changed": "trigger"},
}

# 全部待测参数；只读与不适用的参数也应返回 ARGUMENT_NOT_FOUND。
PARAMS = ["widget_id", "widget_name", "widget_type", "parent", "widget_text",
          "enabled", "checked", "selected", "current", "options", "value",
          "minimum", "maximum", "clicked", "focused", "changed", "visible"]

# 各输出字段首次出现的详细等级。
FIELD_TIER = {"widget_id": 0, "widget_name": 0, "widget_type": 0, "parent": 0,
              "widget_text": 0, "checked": 1, "selected": 1, "current": 1,
              "options": 1, "value": 1, "minimum": 1, "maximum": 1,
              "enabled": 2, "clicked": 2, "focused": 2, "changed": 2,
              "visible": 2}

# 每种形态在 standard 档应出现的类型专属字段集合（widget_text 在 simple 已出现）。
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

    def call(self, cmd):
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
        want = {"result", "widget_id", "widget_name", "widget_type", "parent",
                "widget_text"}
        if level >= 1:
            want |= STD_FIELDS[rec["cls"]]
        if level >= 2:
            want |= {"enabled", "visible", "clicked", "focused", "changed"}
        if set(resp) != want:
            self.fail({"check": target, "tier": tier}, sorted(resp), sorted(want))
        if resp.get("widget_id") != rec["id"]:
            self.fail({"check": target, "widget_id": resp.get("widget_id")},
                      resp.get("widget_id"), rec["id"])
        if resp.get("parent") != rec["parent"]:
            self.fail({"check": target, "parent": resp.get("parent")},
                      resp.get("parent"), rec["parent"])
        return resp

    def expect_fail(self, cmd, resp, tier, code):
        level = TIER_INDEX[tier]
        want = {"result", "error_code"}
        if level >= 1:
            want.add("reason")
        if level >= 2:
            want.add("suggestion")
        if resp.get("result") != "FAILED" or set(resp) != want:
            self.fail(cmd, resp, {"result": "FAILED", "shape": sorted(want),
                                  "code": code})
        if resp.get("error_code") != code:
            self.fail(cmd, resp, {"error_code": code})

    def expect_ok(self, cmd, resp, tier):
        if resp.get("result") != "OK" or set(resp) != {"result"}:
            self.fail(cmd, resp, {"result": "OK", "shape": ["result"]})

    def sample(self, rec, param):
        name = rec["name"]
        if param == "widget_text":
            return "矩阵文本"
        if param in ("enabled", "visible", "clicked", "focused", "changed"):
            return True
        if param == "checked":
            return False
        if param == "selected":
            return True
        if param == "value":
            return 66.0
        if param == "current":
            return {"matrix_group": "高画质", "matrix_flat": "深色",
                    "matrix_plain": "极速", "matrix_grouped": "柔和"}.get(name)
        # 只读与不存在参数的占位值（预期本就是拒绝）。
        return "占位"

    def effect_assert(self, rec, param, mode, targets, base_text):
        """受理步骤的复查：字段值、一次性复位与观察点联动。"""
        cls, tid, name = rec["cls"], rec["id"], rec["name"]
        if mode == "trigger":
            # 触发当帧复查可能仍带 true（同帧读取），等待一帧再断言复位。
            # A same-frame recheck can still see the trigger; wait it out.
            time.sleep(0.1)
            resp = self.check(tid, "complex")
            if resp.get(param) is not False:
                self.fail({"target": tid, "param": param, "expect": "复位为 false"},
                          resp.get(param), False)
            if param != "clicked":
                return
            if cls == "button" and name == "matrix_button":
                eff = self.check(targets["matrix_effect"]["id"], "standard")
                if eff.get("widget_text") != "按钮被点击":
                    self.fail({"effect": "button clicked"}, eff,
                              {"widget_text": "按钮被点击"})
            if cls == "checkbox":
                eff = self.check(targets["matrix_effect"]["id"], "standard")
                if eff.get("widget_text") != "复选已变更":
                    self.fail({"effect": "checkbox clicked"}, eff,
                              {"widget_text": "复选已变更"})
            if cls == "member":
                grp = self.check(targets["matrix_group"]["id"], "standard")
                text = base_text
                if grp.get("current") != text:
                    self.fail({"effect": "member clicked", "expect text": text},
                              grp.get("current"), text)
            if cls == "option":
                top = "matrix_flat" if name.startswith("matrix_flat_") else "matrix_grouped"
                text = base_text
                sel = self.check(targets[top]["id"], "standard")
                if sel.get("current") != text:
                    self.fail({"effect": "option clicked", "expect text": text},
                              sel.get("current"), text)
            return
        value = self.sample(rec, param)
        field_tier = TIERS[FIELD_TIER[param]]
        # 覆盖写入在下一帧的绘制与汇总里体现，复查前先落一帧。
        # Overrides surface on the next drawn frame; settle before recheck.
        time.sleep(0.05)
        resp = self.check(tid, field_tier)
        if resp.get(param) != value:
            self.fail({"recheck": tid, "param": param, "tier": field_tier},
                      resp.get(param), value)
        if param == "widget_text":
            undo = {"request_type": "STATE", "interface": "change_widget_status",
                    "target_id": tid, "complexity": "simple",
                    "widget_text": base_text}
            self.expect_ok(undo, self.call(undo), "simple")
        elif param == "focused":
            undo = {"request_type": "STATE", "interface": "change_widget_status",
                    "target_id": tid, "complexity": "complex", "focused": False}
            self.expect_ok(undo, self.call(undo), "complex")

    def run_target(self, rec, targets):
        tid = rec["id"]
        base = self.expect_check_shape(tid, rec, "standard")
        base_text = base.get("widget_text")
        for tier in TIERS:
            self.expect_check_shape(tid, rec, tier)
            for param in PARAMS:
                spec = TABLES[rec["cls"]].get(param)
                cmd = {"request_type": "STATE", "interface": "change_widget_status",
                       "target_id": tid, "complexity": tier}
                cmd[param] = self.sample(rec, param)
                resp = self.call(cmd)
                if spec is None:
                    self.expect_fail(cmd, resp, tier, "ARGUMENT_NOT_FOUND")
                    continue
                self.expect_ok(cmd, resp, tier)
                self.effect_assert(rec, param, spec, targets, base_text)
                # 下拉父编号点选会切换弹出层：立刻再点一次复位。
                if spec == "trigger" and param == "clicked" and rec["cls"] == "select":
                    again = dict(cmd)
                    self.expect_ok(again, self.call(again), tier)

    def toggle_menu(self, menu_id):
        """给下拉父编号发送一次 clicked，切换弹出层开合。"""
        cmd = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": menu_id, "complexity": "complex", "clicked": True}
        self.expect_ok(cmd, self.call(cmd), "complex")
        time.sleep(0.1)

    def expect_closed_refusal(self, rec):
        """收起菜单中的子项必须拒绝修改并说明原因。"""
        cmd = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": rec["id"], "complexity": "standard",
               "widget_text": "关闭时修改"}
        resp = self.call(cmd)
        self.expect_fail(cmd, resp, "standard", "ACTION_FAILED")
        if "closed dropdown menu" not in resp.get("reason", ""):
            self.fail(cmd, resp, {"reason": "closed dropdown menu"})

    def extras(self, targets):
        """附加抽查：切换可见性、禁用、空参数、错误类型与已删参数。"""
        probe = targets["matrix_probe"]
        probe_id = probe["id"]
        probe_text = self.check(probe_id, "standard").get("widget_text")

        ok = {"request_type": "STATE", "interface": "change_widget_status",
              "target_id": targets["matrix_button"]["id"], "complexity": "standard"}
        self.expect_ok(ok, self.call(ok), "standard")
        ghost = {"request_type": "OBSERVATION", "interface": "check_widget_status",
                 "target_id": 999, "complexity": "standard"}
        self.expect_fail(ghost, self.call(ghost), "standard", "TARGET_ID_INVALID")
        dotted = {"request_type": "OBSERVATION", "interface": "check_widget_status",
                  "target_id": "999.1", "complexity": "simple"}
        self.expect_fail(dotted, self.call(dotted), "simple", "TARGET_ID_INVALID")

        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": targets["matrix_check"]["id"], "complexity": "standard",
               "checked": "yes"}
        self.expect_fail(bad, self.call(bad), "standard", "ARGUMENT_INVALID")
        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": targets["matrix_group"]["id"], "complexity": "standard",
               "current": "不存在"}
        resp = self.call(bad)
        self.expect_fail(bad, resp, "standard", "ARGUMENT_INVALID")
        if "高画质" not in resp.get("reason", ""):
            self.fail(bad, resp, {"reason": "包含成员标签"})

        for removed in ("widget_function", "hovered", "pressed"):
            bad = {"request_type": "STATE", "interface": "change_widget_status",
                   "target_id": targets["matrix_button"]["id"], "complexity": "complex",
                   removed: True}
            self.expect_fail(bad, self.call(bad), "complex", "ARGUMENT_NOT_FOUND")

        switch = {"request_type": "STATE", "interface": "switch_widget_visibility",
                  "target_id": probe_id, "complexity": "complex"}
        extra = dict(switch, visible=True)
        self.expect_fail(extra, self.call(extra), "complex", "ARGUMENT_NOT_FOUND")

        # 切换可见性：隐藏后修改被拒绝，切回后恢复。
        # Hide, refuse, restore, then modify again.
        self.expect_ok(switch, self.call(switch), "complex")
        time.sleep(0.1)
        hidden = self.check(probe_id, "complex")
        if hidden.get("visible") is not False:
            self.fail({"switch": "hide"}, hidden.get("visible"), False)
        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": probe_id, "complexity": "complex",
               "widget_text": "隐藏后修改"}
        resp = self.call(bad)
        self.expect_fail(bad, resp, "complex", "ACTION_FAILED")
        if "switch_widget_visibility" not in resp.get("suggestion", ""):
            self.fail(bad, resp, {"suggestion": "指向 switch_widget_visibility"})
        self.expect_ok(switch, self.call(switch), "complex")
        time.sleep(0.1)
        shown = self.check(probe_id, "complex")
        if shown.get("visible") is not True:
            self.fail({"switch": "show"}, shown.get("visible"), True)

        member = next(rec for rec in targets.values() if rec["cls"] == "member")
        member_switch = {"request_type": "STATE",
                         "interface": "switch_widget_visibility",
                         "target_id": member["id"],
                         "complexity": "complex"}
        resp = self.call(member_switch)
        self.expect_fail(member_switch, resp, "complex", "ACTION_FAILED")
        if targets["matrix_group"]["id"] not in resp.get("suggestion", ""):
            self.fail(member_switch, resp, {"suggestion": "指向组父编号"})

        header = next(rec for rec in targets.values() if rec["cls"] == "header")
        header_switch = {"request_type": "STATE",
                         "interface": "switch_widget_visibility",
                         "target_id": header["id"],
                         "complexity": "complex"}
        resp = self.call(header_switch)
        self.expect_fail(header_switch, resp, "complex", "ACTION_FAILED")
        if targets["matrix_grouped"]["id"] not in resp.get("suggestion", ""):
            self.fail(header_switch, resp, {"suggestion": "指向菜单编号"})

        greet = {"request_type": "OBSERVATION", "interface": "greet",
                 "target_id": 0, "complexity": "standard"}
        resp = self.call(greet)
        if resp.get("project_name") != "egui-dmi":
            self.fail(greet, resp, {"project_name": "egui-dmi"})

        # 最后才禁用探测按钮：可用性没有恢复接口。
        # Disable the probe last; there is no DMI interface to re-enable it.
        disable = {"request_type": "STATE", "interface": "change_widget_status",
                   "target_id": probe_id, "complexity": "complex", "enabled": False}
        self.expect_ok(disable, self.call(disable), "complex")
        time.sleep(0.1)
        bad = {"request_type": "STATE", "interface": "change_widget_status",
               "target_id": probe_id, "complexity": "complex",
               "widget_text": "禁用后修改"}
        resp = self.call(bad)
        self.expect_fail(bad, resp, "complex", "ACTION_FAILED")
        if "no interface to re-enable" not in resp.get("suggestion", ""):
            self.fail(bad, resp, {"suggestion": "说明没有恢复接口"})

    def run(self):
        list_cmd = {"request_type": "OBSERVATION", "interface": "list_widgets",
                    "target_id": 0, "complexity": "complex"}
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
        by_id = {item["id"]: item for item in parsed}

        # 先测试根组件与单选组成员；下拉子项在菜单展开后单独测试。
        # Roots and radio members first; dropdown children run with the popup open.
        for rec in parsed:
            if rec["cls"] not in ("option", "header"):
                self.run_target(rec, targets)

        groups = {}
        for rec in parsed:
            if rec["cls"] in ("option", "header"):
                top = top_select(rec, by_id)
                if top is not None:
                    groups.setdefault(top["id"], []).append(rec)
        for menu_id, children in groups.items():
            first_option = next((rec for rec in children if rec["cls"] == "option"), None)
            if first_option is not None:
                self.expect_closed_refusal(first_option)
            self.toggle_menu(menu_id)
            for rec in children:
                self.run_target(rec, targets)
            self.toggle_menu(menu_id)

        self.extras(targets)
        print(f"矩阵全部通过：{len(parsed)} 个目标 × {len(PARAMS)} 个参数 × 3 个详细等级")
        self.stop()


def top_select(rec, by_id):
    """沿上级编号找到最上层的下拉菜单记录。"""
    cursor = by_id.get(rec["parent"])
    while cursor is not None:
        if cursor["type"] == "select" and cursor["parent"] == "0":
            return cursor
        cursor = by_id.get(cursor["parent"])
    return None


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
