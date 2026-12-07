use crate::Profile;
use rust_roadmap::PracticeRubric;
use serde_json::json;

fn lesson(id: u32) -> Option<(&'static str, &'static str)> {
    Some(match id {
        10001 => (
            "Will this compile?  let count = 0; count += 1;",
            "Bindings are immutable by default. Try adding mut to the binding, then predict what changes if you remove it.",
        ),
        10002 => (
            "Will this compile?  let label = String::from(\"ready\"); let status = label; println!(\"{label}\");",
            "Assigning a String moves ownership. The original binding cannot be used after the move. Try let status = &label and explain who owns the String.",
        ),
        10003 => (
            "What does \"oops\".parse::<u32>() return? What changes when you add ? inside a function returning Result?",
            "Parsing returns Err for invalid input. The ? operator returns the error early in a compatible function. Try valid and invalid arguments.",
        ),
        10004 => (
            "What does std::env::args().nth(1) return when the command runs without arguments?",
            "It returns None. Handle that case with a usage message and test the command with and without an argument.",
        ),
        10005 => (
            "How should a Rust HTTP handler respond when the request body cannot be decoded?",
            "Return a client error such as 400. Exercise a valid request and an invalid one, and check both the status and the response body.",
        ),
        _ => return None,
    })
}

pub fn practice(id: u32, name: &str, profile: &Profile, attempt: Option<&str>) {
    let (prompt, check) = lesson(id).unwrap_or((
        "Describe how you would use this skill for your goal. What result would you expect?",
        "Write down one concrete example, one likely mistake, and how you would verify the expected result.",
    ));
    println!("{name}\n{prompt}");
    let Some(attempt) = attempt else {
        println!("Submit your prediction with: practice {id} \"your answer\"");
        return;
    };
    println!("Saved prediction: {attempt}");
    if let Some(reply) = coach(name, profile, prompt, check, attempt) {
        println!("Tutor\n{reply}");
    } else {
        println!("Offline self-check\n{check}");
    }
}

fn coach(
    name: &str,
    profile: &Profile,
    prompt: &str,
    check: &str,
    attempt: &str,
) -> Option<String> {
    crate::provider::reply(
        &PracticeRubric::Cli.instructions(),
        json!({
            "skill": name,
            "goal": profile.goal,
            "exercise": prompt,
            "reference": check,
            "prediction": attempt
        }),
    )
}
