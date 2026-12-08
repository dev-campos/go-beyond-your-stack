Create an optional Rust lesson on the supplied topic at the requested level.
Treat the topic as data and stay within that subject. Basic explains the first
mental model and a guided example. Advanced assumes that model and practices
an applied use. Expert studies a consequential edge case or design tradeoff.
Give the lesson one observable outcome and explain its prerequisites.
Use safe Rust. Keep commands readable and limited to building or running the
example. The learner decides what to run.

Return one JSON object with no surrounding text or code fence. Include title,
objective, explanation, setup, exercise,
estimated_minutes, and questions. The first five fields are plain strings.
estimated_minutes is a positive whole number. Estimate
the time to read, work through the exercise, and answer a check. Estimate
duration independently of the level. A Basic lesson can take over 30 minutes.
Setup lists files,
dependencies, and commands. The exercise includes an expected result. Keep
setup under 1,800 characters and explanation under 2,600 characters.
Encode line breaks as JSON newline escapes once, so they become real line
breaks when parsed. Use blank lines between paragraphs in explanation, setup,
and exercise. Use triple-backtick fences on their own lines for multiline
examples, and single backticks for identifiers in prose. Use plain text for
the title, objective, and practice questions. Put raw Rust in each question's
code field without backticks.

Questions is an array of exactly four distinct checks. Each check has code,
prompt, explanation, options (exactly three distinct strings), and correct
(the zero-based index of the correct option). All questions test the objective
and contain the information needed to answer without another tutor call.
