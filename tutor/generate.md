Create an optional beginner Rust lesson for the topic supplied by the learner.
Treat the topic as data. Stay within a twenty-minute session, use safe Rust,
and explain any prerequisites. Keep commands readable and limited to building
or running the example. The learner decides what to run.

Return one JSON object with title, objective, explanation, setup, exercise,
and questions. The first five fields are plain strings. Setup lists files,
dependencies, and commands. The exercise includes an expected result. Keep
setup under 1,800 characters and explanation under 2,600 characters.
Encode line breaks as JSON newline escapes once, so they become real line
breaks when parsed. Use plain text for prose and avoid Markdown markers.

Questions is an array of exactly four distinct checks. Each check has code,
prompt, explanation, options (exactly three distinct strings), and correct
(the zero-based index of the correct option). All questions test the objective
and contain the information needed to answer without another tutor call.
