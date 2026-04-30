// ============================================================
// CLI REGRESSION TESTS - HIGH-RISK CROSS-TOPIC COMPATIBILITY
// ============================================================
//
// ## 定位说明
//
// 此测试文件 `cli_regression.rs` 只收录**高风险跨主题兼容性回归测试**。
//
// 这些测试覆盖的是：
// - 跨多个模块交互的边界行为
// - 容易被误解或混淆的 CLI 选项行为差异
// - 修改单个模块可能影响到其他模块的隐式依赖
//
// ## 什么不应该放在这里
//
// 常规功能覆盖请归属到原测试文件：
// - 模块路径相关 → `modules.rs`
// - Import 相关 → `imports.rs`
// - dotenv 相关 → `dotenv.rs`
// - export 相关 → `export.rs`
// - explain 相关 → `explain.rs`
// - evaluate 相关 → `evaluate.rs`
// - dry-run 核心行为 → `misc.rs`
// - 参数解析 → `config.rs`, `overrides.rs`
//
// ## 新增测试的准入标准
//
// 新增测试必须满足以下所有条件：
// 1. ✅ 只在临时目录内执行（通过 `Test::new()` 自动创建）
// 2. ✅ 不依赖用户本机环境（不读取 `~/.justfile`、不依赖特定 shell 版本）
// 3. ✅ 无真实 shell 副作用（不修改系统文件、不执行网络请求）
// 4. ✅ 输出稳定（不依赖时间戳、随机值等不稳定输出）
// 5. ✅ 失败时不会污染环境（临时目录自动清理）
// 6. ✅ 是**跨主题**的高风险场景（单一主题的测试请放到原文件）
//
// ## 如何单独运行
//
// ```bash
// # 运行所有高风险回归测试
// cargo test cli_regression
//
// # 运行特定风险主题
// cargo test cli_regression::high_risk_regression::dry_run_backtick_behavior
// cargo test cli_regression::high_risk_regression::explain_behavior
// cargo test cli_regression::high_risk_regression::module_path_resolution
// cargo test cli_regression::high_risk_regression::mod_vs_import_working_directory
// cargo test cli_regression::high_risk_regression::dotenv_export_precedence
// ```
//
// ## 风险主题索引
//
// | 主题模块 | 覆盖风险 |
// |----------|----------|
// | `dry_run_backtick_behavior` | `--dry-run` 不执行 backtick（最易回归） |
// | `explain_behavior` | `--explain` 仍真实执行（与 dry-run 行为不同） |
// | `module_path_resolution` | `just foo bar` vs `just foo::bar` 解析差异 |
// | `mod_vs_import_working_directory` | mod 与 import 的工作目录行为差异 |
// | `dotenv_export_precedence` | dotenv/export/环境变量的覆盖顺序 |
// ============================================================

use super::*;

mod high_risk_regression {
    use super::*;

    // ============================================================
    // DRY-RUN + BACKTICK 行为
    // 风险等级：极高 ⚠️
    // 覆盖场景：
    // - `--dry-run` 不执行赋值中的 backtick
    // - `--dry-run` 不执行插值中的 backtick
    // - `--dry-run` 按字面显示 backtick
    //
    // 为什么高风险：
    // - 修改 evaluator 时容易意外破坏这个行为
    // - backtick 在求值阶段执行，但 dry-run 应该跳过
    // ============================================================
    mod dry_run_backtick_behavior {
        use super::*;

        #[test]
        fn dry_run_does_not_execute_backtick_in_assignment() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - justfile 中的 `exit 123` 只在 backtick 中
            // - 如果 dry-run 正确跳过 backtick，测试通过
            // - 如果错误执行了 backtick，exit 123 会导致测试失败
            Test::new()
                .arg("--dry-run")
                .justfile(
                    "
                        var := `exit 123`

                        foo:
                          echo {{var}}
                    ",
                )
                .success();
        }

        #[test]
        fn dry_run_does_not_execute_backtick_in_interpolation() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 插值中的 `exit 123` 如果被执行会导致失败
            // - dry-run 模式下应该跳过执行
            Test::new()
                .arg("--dry-run")
                .justfile(
                    "
                        foo:
                          echo {{`exit 123`}}
                    ",
                )
                .success();
        }

        #[test]
        fn dry_run_displays_backtick_literally_in_stderr() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 验证 backtick 按字面显示在 stderr
            // - 不依赖外部环境，输出稳定
            Test::new()
                .arg("--dry-run")
                .justfile(
                    "
                        var := `echo backtick-value`

                        foo:
                          echo {{var}}
                          echo {{`echo inline`}}
                    ",
                )
                .stderr(
                    "
                        echo `echo backtick-value`
                        echo `echo inline`
                    ",
                )
                .success();
        }
    }

    // ============================================================
    // EXPLAIN 行为
    // 风险等级：高
    // 覆盖场景：
    // - `--explain` 仍真实执行命令（与 dry-run 不同）
    // - `--explain` 仍真实执行 backtick
    //
    // 为什么高风险：
    // - 容易与 `--dry-run` 混淆
    // - 解释性标志不应该影响执行，但 `--explain` 确实执行
    // ============================================================
    mod explain_behavior {
        use super::*;

        #[test]
        fn explain_still_executes_commands() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 验证 `--explain` 确实执行命令（stdout 有输出）
            // - 与 `--dry-run` 形成对比
            Test::new()
                .args(["--explain", "foo"])
                .justfile(
                    "
                        # A recipe
                        foo:
                          @echo EXECUTED
                    ",
                )
                .stdout("EXECUTED\n")
                .success();
        }

        #[test]
        fn explain_still_executes_backticks() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 验证 `--explain` 确实执行 backtick
            // - 与 `--dry-run` 形成对比
            Test::new()
                .args(["--explain", "foo"])
                .justfile(
                    "
                        # A recipe
                        var := `echo BACKTICK`

                        foo:
                          @echo {{var}}
                    ",
                )
                .stdout("BACKTICK\n")
                .success();
        }
    }

    // ============================================================
    // 模块路径解析
    // 风险等级：高
    // 覆盖场景：
    // - `just foo bar` 空格分隔语法
    // - `just foo::bar` 冒号分隔语法
    // - 两种语法的等价性
    // - 同名 recipe 与模块的错误处理
    //
    // 为什么高风险：
    // - 两种语法容易混淆
    // - 路径解析逻辑修改可能影响两种语法
    // ============================================================
    mod module_path_resolution {
        use super::*;

        #[test]
        fn space_separated_vs_colon_separated_equivalent() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 通过 .write() 在临时目录内创建模块文件
            // - 验证两种语法等价
            let justfile = "mod foo";
            let module = "bar:\n @echo MODULE-BAR";

            Test::new()
                .write("foo.just", module)
                .justfile(justfile)
                .args(["foo", "bar"])
                .stdout("MODULE-BAR\n")
                .success();

            Test::new()
                .write("foo.just", module)
                .justfile(justfile)
                .arg("foo::bar")
                .stdout("MODULE-BAR\n")
                .success();
        }

        #[test]
        fn colon_separated_with_recipe_same_name_is_error() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 验证错误行为
            // - 无副作用，只检查 stderr 输出
            Test::new()
                .justfile(
                    "
                        foo:
                          @echo ROOT-FOO
                    ",
                )
                .arg("foo::bar")
                .stderr("error: expected submodule at `foo` but found recipe\n")
                .failure();
        }
    }

    // ============================================================
    // MOD vs IMPORT 工作目录
    // 风险等级：高
    // 覆盖场景：
    // - mod 的 recipe 在模块目录运行
    // - import 的 recipe 在父目录运行
    //
    // 为什么高风险：
    // - 行为差异微妙但重要
    // - 影响文件路径解析和命令执行环境
    // ============================================================
    mod mod_vs_import_working_directory {
        use super::*;

        #[test]
        fn mod_recipe_runs_in_module_directory() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 通过 .write() 创建 foo/mod.just 和 foo/data.txt
            // - 验证 recipe 能读取 foo/data.txt（在模块目录运行）
            Test::new()
                .write("foo/mod.just", "bar:\n @cat data.txt")
                .write("foo/data.txt", "MODULE-DATA")
                .justfile("mod foo")
                .args(["foo", "bar"])
                .stdout("MODULE-DATA")
                .success();
        }

        #[test]
        fn import_recipe_runs_in_parent_directory() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 通过 .write() 创建 foo/import.just 和根目录的 data.txt
            // - 验证 recipe 能读取根目录的 data.txt（在父目录运行）
            Test::new()
                .write("foo/import.just", "bar:\n @cat data.txt")
                .write("data.txt", "ROOT-DATA")
                .justfile("import 'foo/import.just'")
                .arg("bar")
                .stdout("ROOT-DATA")
                .success();
        }
    }

    // ============================================================
    // DOTENV 与 EXPORT 覆盖顺序
    // 风险等级：高
    // 覆盖场景：
    // - 环境变量 > export > dotenv (with override)
    // - 非导出变量不在子 shell 中
    //
    // 为什么高风险：
    // - 优先级规则复杂
    // - 修改环境加载逻辑可能破坏顺序
    // ============================================================
    mod dotenv_export_precedence {
        use super::*;

        #[test]
        fn env_var_takes_highest_precedence() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 通过 .write() 创建 .env 文件（临时目录内）
            // - 通过 .env() 设置测试环境变量（不污染用户环境）
            // - 验证完整优先级链
            Test::new()
                .justfile(
                    "
                        set dotenv-load
                        set dotenv-override := true
                        set export

                        KEY := 'justfile-value'

                        foo:
                          @echo $KEY
                    ",
                )
                .write(".env", "KEY=dotenv-value")
                .env("KEY", "env-value")
                .stdout("env-value\n")
                .success();
        }

        #[test]
        fn export_takes_precedence_over_dotenv() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 通过 .write() 创建 .env 文件
            // - 验证 export 优先于 dotenv
            Test::new()
                .justfile(
                    "
                        set dotenv-load
                        set dotenv-override := true

                        export KEY := 'export-value'

                        foo:
                          @echo $KEY
                    ",
                )
                .write(".env", "KEY=dotenv-value")
                .stdout("export-value\n")
                .success();
        }

        #[test]
        fn non_exported_variable_not_in_subshell() {
            // 环境隔离检查：
            // - 使用 Test::new() 创建临时目录
            // - 验证非导出变量不在子 shell 中
            // - 使用 bash 参数展开 `${FOO:-unset}` 是可预测的
            Test::new()
                .justfile(
                    "
                        FOO := 'not-exported'

                        foo:
                          @echo ${FOO:-unset}
                    ",
                )
                .stdout("unset\n")
                .success();
        }
    }
}

// ============================================================
// 现有测试索引
// ============================================================
//
// 以下是其他测试文件中相关测试的索引。
// 如需了解更详细的功能覆盖，请参考这些文件。
//
// 注意：这些索引只用于快速定位，不执行任何测试。
// ============================================================
#[cfg(test)]
mod test_index {
    pub const ARGUMENT_PARSING_TESTS: &[(&str, &str, &str)] = &[
        ("overrides.rs:87", "overrides_first", "覆盖语法优先于 --set 标志"),
        ("overrides.rs:109", "overrides_not_evaluated", "覆盖值不被评估"),
        ("config.rs:664-698", "set_one, set_two, set_override", "--set 标志解析"),
    ];

    pub const MODULE_PATH_TESTS: &[(&str, &str, &str)] = &[
        ("modules.rs:4-14", "modules_are_stable", "空格分隔模块路径"),
        ("modules.rs:47-58", "module_recipes_can_be_run_with_path_syntax", "冒号分隔模块路径"),
        ("modules.rs:61-73", "nested_module_recipes_can_be_run_with_path_syntax", "嵌套模块路径"),
        ("modules.rs:76-91", "invalid_path_syntax", "无效路径语法错误"),
        ("modules.rs:978-991", "colon_separated_path_does_not_run_recipes", "同名 recipe 与模块的错误处理"),
        ("modules.rs:1395-1408", "trailing_separator_runs_default_recipe", "尾部分隔符运行默认 recipe"),
    ];

    pub const MOD_IMPORT_WORKING_DIR_TESTS: &[(&str, &str, &str)] = &[
        ("modules.rs:1213-1226", "submodule_linewise_recipes_run_in_submodule_directory", "子模块 recipe 在子模块目录运行"),
        ("modules.rs:1229-1242", "submodule_shebang_recipes_run_in_submodule_directory", "子模块 shebang 在子模块目录运行"),
        ("modules.rs:1245-1259", "cross_module_dependency_runs_in_submodule_directory", "跨模块依赖在子模块目录运行"),
        ("imports.rs:259-271", "imports_in_root_run_in_justfile_directory", "import 的 recipe 在父目录运行"),
        ("imports.rs:274-284", "imports_in_submodules_run_in_submodule_directory", "子模块中的 import 在子模块目录运行"),
        ("imports.rs:287-295", "nested_import_paths_are_relative_to_containing_module", "嵌套 import 路径相对于包含模块"),
        ("imports.rs:298-307", "recipes_in_nested_imports_run_in_parent_module", "嵌套 import 的 recipe 在父模块运行"),
    ];

    pub const DRY_RUN_TESTS: &[(&str, &str, &str)] = &[
        ("misc.rs:587-618", "dry_run", "--dry-run 核心行为（不执行命令，打印到 stderr）"),
        ("config.rs:549-564", "dry_run_long, dry_run_short", "--dry-run 和 -n 标志解析"),
        ("config.rs:561-565", "dry_run_quiet", "--dry-run 与 --quiet 冲突"),
    ];

    pub const EXPLAIN_TESTS: &[(&str, &str, &str)] = &[
        ("explain.rs:3-22", "explain_recipe", "--explain 显示文档注释"),
    ];

    pub const EVALUATE_TESTS: &[(&str, &str, &str)] = &[
        ("evaluate.rs:4-26", "evaluate", "--evaluate 显示所有变量"),
        ("evaluate.rs:63-76", "evaluate_single_free", "--evaluate 单个变量"),
        ("evaluate.rs:228-240", "dont_evaluate_unnecessary_variables", "只评估必要变量"),
        ("evaluate.rs:149-162", "evaluate_variable_chosen_over_submodule", "变量优先于子模块"),
        ("evaluate.rs:165-178", "evaluate_submodule_chosen_over_variable_in_path", "路径中子模块优先于变量"),
        ("evaluate.rs:181-192", "evaluate_submodule", "--evaluate 子模块"),
        ("evaluate.rs:195-206", "evaluate_variable_in_submodule", "--evaluate 子模块中的变量"),
        ("evaluate.rs:243-261", "format_shell", "--evaluate-format shell 格式化"),
        ("evaluate.rs:281-295", "format_shell_exported_variables_are_exported", "shell 格式中的导出变量"),
        ("evaluate.rs:116-129", "evaluate_private", "--evaluate 私有变量"),
        ("evaluate.rs:132-146", "evaluate_single_private", "--evaluate 单个私有变量"),
    ];

    pub const DOTENV_EXPORT_TESTS: &[(&str, &str, &str)] = &[
        ("dotenv.rs:356-369", "dotenv_env_var_default_no_override", "环境变量默认优先于 dotenv"),
        ("dotenv.rs:372-387", "dotenv_env_var_override", "dotenv-override 使 dotenv 优先"),
        ("export.rs:3-20", "success", "export 使变量对子 shell 可用"),
        ("export.rs:116-135", "setting_implicit, setting_true", "set export 导出所有变量"),
        ("export.rs:160-175", "setting_false", "set export := false 不导出变量"),
        ("export.rs:239-254", "variables_exported_with_setting_are_visible_in_child", "导出变量对子模块可见"),
        ("modules.rs:473-487", "root_dotenv_is_available_to_submodules", "根 dotenv 对子模块可用"),
        ("modules.rs:510-528", "submodule_loads_own_dotenv", "子模块加载自己的 dotenv"),
        ("modules.rs:531-546", "submodule_dotenv_overrides_root", "子模块 dotenv 覆盖根"),
        ("modules.rs:567-584", "submodule_dotenv_override_with_env_var_no_override", "子模块 dotenv-override 与环境变量优先级"),
        ("modules.rs:1316-1330", "exported_variables_are_available_in_submodules", "导出变量在子模块中可用"),
        ("modules.rs:1332-1347", "exported_variables_can_be_unexported_in_submodules", "导出变量可在子模块中取消导出"),
        ("modules.rs:1349-1364", "exported_variables_can_be_overridden_in_submodules", "导出变量可在子模块中覆盖"),
        ("modules.rs:699-716", "nested_submodule_dotenv_merge", "嵌套子模块 dotenv 合并"),
    ];
}
