use super::*;

#[test]
fn spaced_path_recipe_then_module_uses_recipe_with_args() {
    Test::new()
        .justfile(
            "
            foo bar:
                @echo foo with arg={{bar}}

            mod baz
            ",
        )
        .write("baz.just", "qux:\n @echo BAZ::QUX")
        .args(["foo", "baz"])
        .stdout("foo with arg=baz\n")
        .success();
}

#[test]
fn spaced_path_module_then_recipe_uses_module_recipe() {
    Test::new()
        .justfile(
            "
            mod foo
            ",
        )
        .write("foo.just", "bar:\n @echo FOO::BAR")
        .args(["foo", "bar"])
        .stdout("FOO::BAR\n")
        .success();
}

#[test]
fn colon_path_recipe_in_middle_reports_expected_submodule_but_found_recipe() {
    Test::new()
        .justfile("foo:")
        .args(["foo::baz"])
        .stderr("error: expected submodule at `foo` but found recipe\n")
        .failure();
}

#[test]
fn colon_path_nested_recipe_in_middle_reports_expected_submodule_but_found_recipe() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:")
        .args(["foo::bar::baz"])
        .stderr("error: expected submodule at `foo::bar` but found recipe\n")
        .failure();
}

#[test]
fn alias_resolution_works_with_show() {
    Test::new()
        .justfile("foo:\n    bar\nalias f := foo")
        .args(["--show", "f"])
        .stdout(
            "
            alias f := foo
            foo:
                bar
            ",
        )
        .success();
}

#[test]
fn alias_resolution_works_with_run() {
    Test::new()
        .justfile("foo:\n    @echo FOO\nalias f := foo")
        .arg("f")
        .stdout("FOO\n")
        .success();
}

#[test]
fn private_recipe_not_accessible() {
    Test::new()
        .justfile(
            "
            [private]
            foo:
                @echo FOO
            ",
        )
        .arg("foo")
        .stderr("error: recipe `foo` is private\n")
        .failure();
}

#[test]
fn default_recipe_called_with_no_arguments() {
    Test::new()
        .justfile(
            "
            default:
                @echo DEFAULT

            other:
                @echo OTHER
            ",
        )
        .args([])
        .stdout("DEFAULT\n")
        .success();
}

#[test]
fn show_unknown_recipe_with_suggestion() {
    Test::new()
        .justfile("hello:")
        .args(["--show", "hell"])
        .stderr("error: recipe `hell` does not exist\nDid you mean `hello`?\n")
        .failure();
}

#[test]
fn show_module_recipe_with_colon_path() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n @echo MODULE")
        .args(["--show", "foo::bar"])
        .stdout("bar:\n    @echo MODULE\n")
        .success();
}

#[test]
fn show_module_recipe_with_spaced_path() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n @echo MODULE")
        .args(["--show", "foo bar"])
        .stdout("bar:\n    @echo MODULE\n")
        .success();
}

#[test]
fn import_recipe_accessible_via_name() {
    Test::new()
        .justfile("import 'foo.just'")
        .write("foo.just", "bar:\n @echo IMPORTED")
        .arg("bar")
        .stdout("IMPORTED\n")
        .success();
}

#[test]
fn import_recipe_not_accessible_via_module_path() {
    Test::new()
        .justfile("import 'foo.just'")
        .write("foo.just", "bar:\n @echo IMPORTED")
        .args(["foo::bar"])
        .stderr("error: module path `foo` does not exist\n")
        .failure();
}

#[test]
fn run_recipe_with_parameters() {
    Test::new()
        .justfile(
            "
            foo bar:
                @echo foo with {{bar}}
            ",
        )
        .args(["foo", "baz"])
        .stdout("foo with baz\n")
        .success();
}

#[test]
fn run_module_recipe_with_spaced_path() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar baz:\n @echo FOO::BAR with {{baz}}")
        .args(["foo", "bar", "qux"])
        .stdout("FOO::BAR with qux\n")
        .success();
}

#[test]
fn run_module_recipe_with_colon_path() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n @echo FOO::BAR")
        .args(["foo::bar"])
        .stdout("FOO::BAR\n")
        .success();
}

#[test]
fn usage_shows_alias() {
    Test::new()
        .justfile(
            "
            foo:
                @echo FOO

            alias f := foo
            ",
        )
        .args(["--usage", "f"])
        .stdout(
            "
            alias f := foo
            Usage: just foo
            ",
        )
        .success();
}

#[test]
fn unknown_submodule_error_with_full_path() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:")
        .args(["--show", "foo::bar::baz"])
        .stderr("error: module path `foo::bar::baz` does not exist\n")
        .failure();
}

#[test]
fn same_path_resolution_consistency_between_run_show_usage() {
    Test::new()
        .justfile(
            "
            foo:
                @echo RUNNING

            alias f := foo
            ",
        )
        .arg("f")
        .stdout("RUNNING\n")
        .success();

    Test::new()
        .justfile(
            "
            foo:
                echo DUMMY

            alias f := foo
            ",
        )
        .args(["--show", "f"])
        .stdout(
            "
            alias f := foo
            foo:
                echo DUMMY
            ",
        )
        .success();

    Test::new()
        .justfile(
            "
            foo:
                echo DUMMY

            alias f := foo
            ",
        )
        .args(["--usage", "f"])
        .stdout(
            "
            alias f := foo
            Usage: just foo
            ",
        )
        .success();
}

#[test]
fn module_path_resolution_consistency_between_run_show_usage() {
    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n @echo MODULE_BAR")
        .args(["foo", "bar"])
        .stdout("MODULE_BAR\n")
        .success();

    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n echo MODULE_BAR")
        .args(["--show", "foo::bar"])
        .stdout("bar:\n    echo MODULE_BAR\n")
        .success();

    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n echo MODULE_BAR")
        .args(["--usage", "foo::bar"])
        .stdout("Usage: just foo::bar\n")
        .success();
}

#[test]
fn default_recipe_resolution_consistency() {
    Test::new()
        .justfile(
            "
            default:
                @echo DEFAULT
            ",
        )
        .args([])
        .stdout("DEFAULT\n")
        .success();

    Test::new()
        .justfile("mod foo")
        .write("foo.just", "bar:\n @echo DEFAULT_IN_MODULE")
        .arg("foo")
        .stdout("DEFAULT_IN_MODULE\n")
        .success();
}

#[test]
fn private_recipe_error_consistency() {
    Test::new()
        .justfile(
            "
            [private]
            secret:
                @echo SECRET
            ",
        )
        .arg("secret")
        .stderr("error: recipe `secret` is private\n")
        .failure();

    Test::new()
        .justfile(
            "
            [private]
            secret:
                echo SECRET
            ",
        )
        .args(["--show", "secret"])
        .stderr("error: recipe `secret` is private\n")
        .failure();

    Test::new()
        .justfile(
            "
            [private]
            secret:
                echo SECRET
            ",
        )
        .args(["--usage", "secret"])
        .stderr("error: recipe `secret` is private\n")
        .failure();
}

#[test]
fn unknown_recipe_error_consistency() {
    Test::new()
        .justfile("exists:")
        .arg("nonexistent")
        .stderr("error: recipe `nonexistent` does not exist\nDid you mean `exists`?\n")
        .failure();

    Test::new()
        .justfile("exists:")
        .args(["--show", "nonexistent"])
        .stderr("error: recipe `nonexistent` does not exist\nDid you mean `exists`?\n")
        .failure();

    Test::new()
        .justfile("exists:")
        .args(["--usage", "nonexistent"])
        .stderr("error: recipe `nonexistent` does not exist\nDid you mean `exists`?\n")
        .failure();
}

#[test]
fn expected_submodule_but_found_recipe_error_consistency() {
    Test::new()
        .justfile("foo:")
        .args(["foo::bar"])
        .stderr("error: expected submodule at `foo` but found recipe\n")
        .failure();

    Test::new()
        .justfile("foo:")
        .args(["--show", "foo::bar"])
        .stderr("error: module path `foo::bar` does not exist\n")
        .failure();

    Test::new()
        .justfile("foo:")
        .args(["--usage", "foo::bar"])
        .stderr("error: module path `foo::bar` does not exist\n")
        .failure();
}
