use super::*;

#[test]
fn plan_simple_recipe() {
  Test::new()
    .justfile(
      "
        build:
          echo 'Building...'
      ",
    )
    .args(["--plan", "build"])
    .stdout_regex("=== Recipe: build ===")
    .success();
}

#[test]
fn plan_recipe_with_parameters() {
  Test::new()
    .justfile(
      "
        greet name='World':
          echo 'Hello {{name}}!'
      ",
    )
    .args(["--plan", "greet"])
    .stdout_regex("name: default=World")
    .success();
}

#[test]
fn plan_recipe_with_actual_parameters() {
  Test::new()
    .justfile(
      "
        greet name='World':
          echo 'Hello {{name}}!'
      ",
    )
    .args(["--plan", "greet", "Alice"])
    .stdout_regex("actual=Alice")
    .success();
}

#[test]
fn plan_recipe_with_dependencies() {
  Test::new()
    .justfile(
      "
        install: build
          echo 'Installing...'
        
        build:
          echo 'Building...'
      ",
    )
    .args(["--plan", "install"])
    .stdout_regex("Execution Order:")
    .stdout_regex("=> install")
    .success();
}

#[test]
fn plan_recipe_with_backtick() {
  Test::new()
    .justfile(
      "
        version := `git describe`
        build:
          echo 'Building version {{version}}'
      ",
    )
    .args(["--plan", "build"])
    .stdout_regex("<runtime:")
    .success();
}

#[test]
fn plan_recipe_with_variable() {
  Test::new()
    .justfile(
      "
        target := 'debug'
        build:
          echo 'Building in {{target}} mode'
      ",
    )
    .args(["--plan", "build"])
    .stdout_regex("<variable:")
    .success();
}

#[test]
fn plan_unknown_recipe() {
  Test::new()
    .justfile(
      "
        build:
          echo 'Building...'
      ",
    )
    .args(["--plan", "unknown"])
    .stderr_regex("error:.*recipe.*unknown")
    .failure();
}

#[test]
fn plan_with_subsequents() {
  Test::new()
    .justfile(
      "
        test && cleanup: build
          echo 'Testing...'
        
        build:
          echo 'Building...'
        
        cleanup:
          echo 'Cleaning up...'
      ",
    )
    .args(["--plan", "test"])
    .stdout_regex("Execution Order:")
    .success();
}

#[test]
fn plan_recipe_with_function_call() {
  Test::new()
    .justfile(
      "
        build:
          echo 'OS: {{os()}}'
      ",
    )
    .args(["--plan", "build"])
    .stdout_regex("<runtime:os\\(\\)>")
    .success();
}

#[test]
fn explain_still_works() {
  Test::new()
    .justfile(
      "
        # List some fruits
        fruits:
          echo 'apple peach dragonfruit'
      ",
    )
    .args(["--explain", "fruits"])
    .stdout("apple peach dragonfruit\n")
    .stderr(
      "
        #### List some fruits
        echo 'apple peach dragonfruit'
      ",
    )
    .success();
}

#[test]
fn plan_module_recipe_with_path_syntax() {
  Test::new()
    .write("foo.just", "bar:\n @echo BAR")
    .justfile(
      "
        mod foo
      ",
    )
    .args(["--plan", "foo::bar"])
    .stdout_regex("=== Recipe: foo::bar ===")
    .success();
}

#[test]
fn plan_module_recipe_with_spaced_syntax() {
  Test::new()
    .write("foo.just", "bar:\n @echo BAR")
    .justfile(
      "
        mod foo
      ",
    )
    .args(["--plan", "foo", "bar"])
    .stdout_regex("=== Recipe: foo bar ===")
    .success();
}

#[test]
fn plan_nested_module_recipe() {
  Test::new()
    .write("foo.just", "mod bar")
    .write("bar.just", "baz:\n @echo BAZ")
    .justfile(
      "
        mod foo
      ",
    )
    .args(["--plan", "foo::bar::baz"])
    .stdout_regex("=== Recipe: foo::bar::baz ===")
    .success();
}

#[test]
fn plan_module_recipe_with_parameters() {
  Test::new()
    .write("foo.just", "greet name='World':\n @echo Hello {{name}}")
    .justfile(
      "
        mod foo
      ",
    )
    .args(["--plan", "foo::greet", "Alice"])
    .stdout_regex("=== Recipe: foo::greet ===")
    .stdout_regex("name: default=World")
    .stdout_regex("actual=Alice")
    .success();
}

#[test]
fn plan_imported_recipe() {
  Test::new()
    .tree(tree! {
      "import.justfile": "
        imported:
          @echo IMPORTED
      ",
    })
    .justfile(
      "
        import './import.justfile'

        local: imported
          @echo LOCAL
      ",
    )
    .args(["--plan", "imported"])
    .stdout_regex("=== Recipe: imported ===")
    .success();
}

#[test]
fn plan_local_recipe_with_imported_dependency() {
  Test::new()
    .tree(tree! {
      "import.justfile": "
        setup:
          @echo SETUP
      ",
    })
    .justfile(
      "
        import './import.justfile'

        build: setup
          @echo BUILD
      ",
    )
    .args(["--plan", "build"])
    .stdout_regex("=== Recipe: build ===")
    .stdout_regex("setup")
    .success();
}
