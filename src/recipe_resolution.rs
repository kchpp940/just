use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct RecipeResolution<'src, 'run> {
    pub(crate) recipe: &'run Recipe<'src>,
    pub(crate) module: &'run Justfile<'src>,
    pub(crate) recipe_path: Modulepath,
    pub(crate) consumed: usize,
    pub(crate) remaining: &'run [&'run str],
    pub(crate) via_alias: Option<&'run Alias<'src>>,
    pub(crate) is_default: bool,
}

pub(crate) struct Resolver<'src: 'run, 'run> {
    root: &'run Justfile<'src>,
}

impl<'src: 'run, 'run> Resolver<'src, 'run> {
    pub(crate) fn new(root: &'run Justfile<'src>) -> Self {
        Self { root }
    }

    pub(crate) fn resolve(
        &self,
        arguments: &'run [&'run str],
    ) -> RunResult<'src, RecipeResolution<'src, 'run>> {
        if arguments.is_empty() {
            return self.resolve_default();
        }

        let first = arguments[0];

        if first.contains(':') {
            self.resolve_modulepath(arguments)
        } else {
            self.resolve_spaced(arguments)
        }
    }

    pub(crate) fn resolve_path(
        &self,
        path: &Modulepath,
    ) -> RunResult<'src, RecipeResolution<'src, 'run>> {
        let mut current = self.root;

        for name in &path.components[0..path.components.len().saturating_sub(1)] {
            current = current
                .modules
                .get(name)
                .ok_or_else(|| Error::UnknownSubmodule {
                    path: path.to_string(),
                })?;
        }

        let name = path.components.last().ok_or_else(|| {
            if current.recipes.is_empty() {
                Error::NoRecipes
            } else {
                Error::NoDefaultRecipe
            }
        })?;

        if let Some(alias) = current.get_alias(name) {
            return Ok(RecipeResolution {
                recipe: &alias.target,
                module: current,
                recipe_path: path.clone(),
                consumed: 0,
                remaining: &[],
                via_alias: Some(alias),
                is_default: false,
            });
        }

        if let Some(recipe) = current.get_recipe(name) {
            return Ok(RecipeResolution {
                recipe,
                module: current,
                recipe_path: path.clone(),
                consumed: 0,
                remaining: &[],
                via_alias: None,
                is_default: false,
            });
        }

        Err(Error::UnknownRecipe {
            recipe: name.to_owned(),
            suggestion: current.suggest_recipe(name),
        })
    }

    fn resolve_modulepath(
        &self,
        arguments: &'run [&'run str],
    ) -> RunResult<'src, RecipeResolution<'src, 'run>> {
        let first = arguments[0];

        let path = if self.next_is_last(arguments) {
            first.strip_suffix("::").unwrap_or(first)
        } else {
            first
        };

        let modulepath = Modulepath::try_from([path].as_slice()).map_err(|()| {
            Error::UnknownRecipe {
                recipe: first.into(),
                suggestion: None,
            }
        })?;

        let (recipe, consumed, via_default) =
            self.resolve_recipe_from_modulepath_components(&modulepath.components, true)?;

        let via_alias = if via_default {
            None
        } else {
            self.find_alias_for_modulepath_recipe(
                &modulepath.components,
                consumed,
                recipe,
            )
        };

        let recipe_path = recipe.recipe_path().clone();
        let module = self.get_module_for_recipe(recipe)?;

        Ok(RecipeResolution {
            recipe,
            module,
            recipe_path,
            consumed: 1,
            remaining: &arguments[1..],
            via_alias,
            is_default: via_default,
        })
    }

    fn resolve_spaced(
        &self,
        arguments: &'run [&'run str],
    ) -> RunResult<'src, RecipeResolution<'src, 'run>> {
        let (recipe, consumed, via_default) =
            self.resolve_recipe_from_modulepath_components(arguments, false)?;

        let via_alias = if via_default {
            None
        } else if consumed < arguments.len() {
            None
        } else {
            self.find_alias_for_spaced_recipe(arguments, consumed, recipe)
        };

        let recipe_path = recipe.recipe_path().clone();
        let module = self.get_module_for_recipe(recipe)?;

        Ok(RecipeResolution {
            recipe,
            module,
            recipe_path,
            consumed,
            remaining: &arguments[consumed..],
            via_alias,
            is_default: via_default,
        })
    }

    fn resolve_recipe_from_modulepath_components(
        &self,
        args: &[impl AsRef<str>],
        modulepath: bool,
    ) -> RunResult<'src, (&'run Recipe<'src>, usize, bool)> {
        let mut current = self.root;
        let mut path = Vec::new();

        for (i, arg) in args.iter().enumerate() {
            let arg = arg.as_ref();

            path.push(arg.to_string());

            if let Some(module) = current.modules.get(arg) {
                current = module;
            } else if let Some(recipe) = current.get_recipe(arg) {
                if modulepath && i + 1 < args.len() {
                    return Err(Error::ExpectedSubmoduleButFoundRecipe {
                        path: path.join("::"),
                    });
                }
                return Ok((recipe, i + 1, false));
            } else {
                if modulepath && i + 1 < args.len() {
                    return Err(Error::UnknownSubmodule {
                        path: path.join("::"),
                    });
                }

                return Err(Error::UnknownRecipe {
                    recipe: if modulepath {
                        path.join("::")
                    } else {
                        path.join(" ")
                    },
                    suggestion: current.suggest_recipe(arg),
                });
            }
        }

        if let Some(recipe) = &current.default {
            recipe.check_can_be_default_recipe()?;
            Ok((recipe, args.len(), true))
        } else if current.recipes.is_empty() {
            Err(Error::NoRecipes)
        } else {
            Err(Error::NoDefaultRecipe)
        }
    }

    fn resolve_default(&self) -> RunResult<'src, RecipeResolution<'src, 'run>> {
        if let Some(recipe) = &self.root.default {
            recipe.check_can_be_default_recipe()?;
            Ok(RecipeResolution {
                recipe,
                module: self.root,
                recipe_path: recipe.recipe_path().clone(),
                consumed: 0,
                remaining: &[],
                via_alias: None,
                is_default: true,
            })
        } else if self.root.recipes.is_empty() {
            Err(Error::NoRecipes)
        } else {
            Err(Error::NoDefaultRecipe)
        }
    }

    fn next_is_last(&self, arguments: &[&str]) -> bool {
        arguments.len() == 1
    }

    fn get_module_for_recipe(
        &self,
        recipe: &'run Recipe<'src>,
    ) -> RunResult<'src, &'run Justfile<'src>> {
        self.get_module_at_path(recipe.module_path())
    }

    fn get_module_at_path(&self, path: &Modulepath) -> RunResult<'src, &'run Justfile<'src>> {
        let mut current = self.root;
        for name in &path.components {
            if let Some(module) = current.modules.get(name) {
                current = module;
            } else {
                return Err(Error::UnknownSubmodule {
                    path: path.to_string(),
                });
            }
        }
        Ok(current)
    }

    fn find_alias_for_modulepath_recipe(
        &self,
        components: &[String],
        consumed: usize,
        recipe: &'run Recipe<'src>,
    ) -> Option<&'run Alias<'src>> {
        if consumed > components.len() {
            return None;
        }
        let module = self.get_module_for_recipe(recipe).ok()?;
        let last_name = components.get(consumed.saturating_sub(1))?;
        module.get_alias(last_name)
    }

    fn find_alias_for_spaced_recipe(
        &self,
        arguments: &[&str],
        consumed: usize,
        recipe: &'run Recipe<'src>,
    ) -> Option<&'run Alias<'src>> {
        let module = self.get_module_for_recipe(recipe).ok()?;
        let last_name = arguments.get(consumed.saturating_sub(1))?;
        module.get_alias(last_name)
    }
}
