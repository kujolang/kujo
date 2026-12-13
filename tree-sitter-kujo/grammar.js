const PREC = {
  PIPE: 1,
  COALESCE: 2,
  OR: 3,
  AND: 4,
  EQUALITY: 5,
  COMPARISON: 6,
  ADD: 7,
  MULTIPLY: 8,
  UNARY: 9,
  POSTFIX: 10,
};

function commaSeparated(rule) {
  return seq(rule, repeat(seq(',', rule)), optional(','));
}

module.exports = grammar({
  name: 'kujo',

  extras: $ => [
    /\s/,
    $.comment,
  ],

  word: $ => $.identifier,

  // A brace after an identifier can start a struct literal or a control body.
  conflicts: $ => [[$._expression, $.struct_literal]],

  rules: {
    source_file: $ => repeat($._statement),

    _statement: $ => choice(
      ';',
      $.function_definition,
      $.struct_definition,
      $.enum_definition,
      $.import_statement,
      $.assignment_statement,
      $.variable_declaration,
      $.expression_statement,
      $.return_statement,
      $.if_statement,
      $.for_statement,
      $.while_statement,
      $.loop_statement,
      $.break_statement,
      $.continue_statement,
      $.try_statement,
      $.match_statement,
    ),

    block: $ => seq('{', repeat($._statement), '}'),

    function_definition: $ => seq(
      optional('export'), optional('async'), 'func', optional('*'),
      field('name', $.identifier),
      '(', optional($.parameter_list), ')',
      optional(seq('->', field('return_type', $.type_annotation))),
      field('body', $.block),
    ),

    parameter_list: $ => commaSeparated(seq(
      $.identifier, optional(seq(':', $.type_annotation)),
    )),

    type_annotation: $ => seq(
      $.identifier,
      optional(seq('<', commaSeparated($.type_annotation), '>')),
      repeat(choice('?', seq('[', ']'))),
    ),

    struct_definition: $ => seq(
      'struct', field('name', $.identifier),
      '{', repeat(choice($.struct_field, $.function_definition)), '}',
    ),

    struct_field: $ => seq(
      field('name', $.identifier), optional(seq(':', $.type_annotation)), optional(','),
    ),

    enum_definition: $ => seq(
      'enum', field('name', $.identifier),
      '{', optional(commaSeparated(field('variant', $.identifier))), '}',
    ),

    import_statement: $ => choice(
      seq('import', field('module', $.identifier)),
      seq(
        'from', field('module', $.module_path), 'import',
        field('symbol', $.identifier), repeat(seq(',', field('symbol', $.identifier))),
      ),
    ),

    module_path: $ => seq($.identifier, repeat(seq('.', $.identifier))),

    variable_declaration: $ => prec.right(seq(
      choice('let', 'const', 'mut'),
      field('name', $.identifier), optional(seq(':', $.type_annotation)),
      choice(':=', '='), field('value', $._expression),
    )),

    assignment_statement: $ => prec.right(seq(
      field('target', choice($.identifier, $.field_access, $.index_expression)),
      choice(':=', '=', '+=', '-=', '*=', '/=', '%='),
      field('value', $._expression),
    )),

    return_statement: $ => prec.right(seq('return', optional($._expression))),

    if_statement: $ => seq(
      'if',
      field('condition', $._expression),
      $.block,
      optional(seq('else', choice($.block, $.if_statement)))
    ),

    for_statement: $ => seq(
      'for',
      field('iterator', $.identifier),
      'in',
      field('iterable', $._expression),
      $.block
    ),

    while_statement: $ => seq(
      'while',
      field('condition', $._expression),
      $.block
    ),

    loop_statement: $ => seq('loop', optional(seq('while', field('condition', $._expression))), $.block),
    break_statement: $ => 'break',
    continue_statement: $ => 'continue',

    try_statement: $ => seq(
      'try', field('body', $.block),
      'except', field('error', $.identifier), field('handler', $.block),
    ),

    match_statement: $ => seq(
      'match', field('value', $._expression), '{', repeat(choice($.case_clause, $.default_clause)), '}',
    ),

    case_clause: $ => seq('case', field('pattern', $.case_pattern), ':', $.block),

    case_pattern: $ => seq(
      $.identifier, optional(seq('::', $.identifier)), optional(seq('(', $.identifier, ')')),
    ),

    default_clause: $ => seq('default', ':', $.block),

    expression_statement: $ => prec.right($._expression),

    _expression: $ => choice(
      $.call_expression, $.index_expression, $.field_access, $.optional_field_access, $.try_expression,
      $.parenthesized_expression, $.unary_expression, $.await_expression, $.binary_expression,
      $.array, $.dictionary, $.struct_literal, $.enum_variant,
      $.string, $.number, $.boolean, $.null, $.identifier,
    ),

    call_expression: $ => prec.left(PREC.POSTFIX, seq(
      field('function', $._expression), '(', optional($.argument_list), ')',
    )),

    argument_list: $ => commaSeparated($._expression),

    index_expression: $ => prec.left(PREC.POSTFIX, seq(
      field('object', $._expression), '[', field('index', $._expression), ']',
    )),

    field_access: $ => prec.left(PREC.POSTFIX, seq(
      field('object', $._expression), '.', field('field', $.identifier),
    )),

    optional_field_access: $ => prec.left(PREC.POSTFIX, seq(
      field('object', $._expression), '?.', field('field', $.identifier),
    )),

    enum_variant: $ => seq(field('type', $.identifier), '::', field('variant', $.identifier)),
    try_expression: $ => prec.left(PREC.POSTFIX, seq($._expression, '?')),
    parenthesized_expression: $ => seq('(', $._expression, ')'),
    unary_expression: $ => prec.right(PREC.UNARY, seq(choice('!', '-'), $._expression)),
    await_expression: $ => prec.right(PREC.UNARY, seq('await', $._expression)),

    binary_expression: $ => choice(
      ...[
        [PREC.PIPE, '|>'],
        [PREC.COALESCE, '??'],
        [PREC.OR, '||'],
        [PREC.AND, '&&'],
        [PREC.EQUALITY, choice('==', '!=')],
        [PREC.COMPARISON, choice('<', '<=', '>', '>=')],
        [PREC.ADD, choice('+', '-')],
        [PREC.MULTIPLY, choice('*', '/', '%')],
      ].map(([precedence, operator]) => prec.left(precedence, seq(
        field('left', $._expression), field('operator', operator), field('right', $._expression),
      ))),
    ),

    spread_element: $ => seq('...', $._expression),
    array: $ => seq('[', optional(commaSeparated(choice($._expression, $.spread_element))), ']'),
    dictionary: $ => seq('{', optional(commaSeparated(choice($.dictionary_pair, $.spread_element))), '}'),
    dictionary_pair: $ => seq(choice($.string, $.identifier), ':', $._expression),

    struct_literal: $ => seq(
      field('name', $.identifier), '{', optional(commaSeparated($.field_initializer)), '}',
    ),

    field_initializer: $ => seq(field('name', $.identifier), ':', field('value', $._expression)),

    identifier: $ => /[a-zA-Z_][\p{Alphabetic}\p{Number}_]*/u,
    number: $ => /[0-9]+(\.[0-9]+)?/,
    string: $ => /"([^"\\]|\\.)*"/,
    boolean: $ => choice('true', 'false'),
    null: $ => 'null',
    comment: $ => token(choice(
      seq('//', /[^\n]*/),
      seq('#', /[^\n]*/),
      seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/')
    )),
  },
});
