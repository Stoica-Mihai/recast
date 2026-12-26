Rewrite code by its syntax tree. A preview, unless `apply` is set. Read its diffs, then repeat the call with `apply`, and its `digest` as `expect`.

The template replaces the whole node. `fn $NAME() {}` also matches `pub async fn f() -> T {}`, and what the template leaves out, such as `pub`, is deleted. To change one part, name it `@root` in a `query`.

Rename functions without parameters, but not their calls:
`{ "lang":"rust", "query":"(function_item name: (identifier) @root parameters: (parameters) @p (#eq? @p \"()\") (#not-match? @root \"_v2$\"))", "template":"${root}_v2" }`
Delete a function with its attributes and doc comments:
`{ "lang":"rust", "ast_pattern":"fn old_test() { $$$BODY }", "template":"", "include_leading_attrs":true }`
