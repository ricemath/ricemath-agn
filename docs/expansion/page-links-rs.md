# Function page reading aids

The function page now has a plain introduction, linked uses and topics, a glossary and a map of calls.
Each function group has a paragraph that links its inputs, outputs and alternatives to related groups.
Two SVG call maps show the mass and light path and the gas outflow path.

There are no new Rust signatures or numerical methods.
Numerical accuracy is unchanged because no calculation, coefficient or existing function description changed.
A byte comparison with the task base restores the original page after removing the additions.

The focused page and uncertainty-guide tests pass.
The page checker, local link checks, SVG checks, formatting and workspace clippy pass.
External link verification remains for a connected review after merge.
The full project gate remains for merge tests, as required by the task.
