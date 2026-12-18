(function_declaration
  body: (enclosed_expr
    "{"
    (_)* @function.inside
    "}")) @function.around

(comment) @comment.inside
(comment) @comment.around
