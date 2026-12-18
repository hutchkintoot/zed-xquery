; Imports and declarations; functions with their parameters.
(module_declaration
  "module" @context
  prefix: (name) @name) @item

(module_import
  "import" @context
  "module" @context
  uri: (string) @name) @item

(namespace_declaration
  "namespace" @context
  prefix: (name) @name) @item

(variable_declaration
  "variable" @context
  name: (variable) @name) @item

(function_declaration
  (annotation)* @context
  "function" @context
  name: (_) @name
  parameters: (parameter_list) @context.extra) @item

(option_declaration
  "option" @context
  name: (_) @name) @item
