; Block structure of MDRS documents (tree-sitter-markdown). Inline content is highlighted by the
; injected markdown-inline language. `:::directive` lines parse as paragraphs; the language server
; reports their errors.

(atx_heading (inline) @title)
(setext_heading (paragraph) @title)

[
  (atx_h1_marker)
  (atx_h2_marker)
  (atx_h3_marker)
  (atx_h4_marker)
  (atx_h5_marker)
  (atx_h6_marker)
  (setext_h1_underline)
  (setext_h2_underline)
] @punctuation.special

[
  (list_marker_plus)
  (list_marker_minus)
  (list_marker_star)
  (list_marker_dot)
  (list_marker_parenthesis)
] @punctuation.list_marker

[
  (task_list_marker_checked)
  (task_list_marker_unchecked)
] @punctuation.special

(block_quote_marker) @punctuation.special
(thematic_break) @punctuation.special

[
  (indented_code_block)
  (fenced_code_block)
] @text.literal

(fenced_code_block_delimiter) @punctuation.embedded
(info_string (language) @attribute)

(link_reference_definition
  (link_label) @link_text
  (link_destination) @link_uri)

[
  (minus_metadata)
  (plus_metadata)
] @comment

(html_block) @embedded

(pipe_table_header (pipe_table_cell) @title)
[
  (pipe_table_delimiter_row)
  "|"
] @punctuation.delimiter
