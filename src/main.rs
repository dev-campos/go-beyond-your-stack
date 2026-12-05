mod tutor;
mod provider;

use serde::{Deserialize, Serialize};
use std::{error::Error, fs, io, path::Path};

const STATE: &str = ".roadmap.json";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Skill {
    id: u32,
    name: String,
    parent_id: Option<u32>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Profile {
    experience: String,
    goal: String,
    known: std::collections::BTreeMap<u32, String>,
    added: Vec<u32>,
    removed: Vec<u32>,
    completed: Vec<u32>,
    attempts: std::collections::BTreeMap<u32, String>,
}

fn skill(graph: &[Skill], id: u32) -> Result<&Skill> {
    graph.iter().find(|skill| skill.id == id).ok_or_else(|| {
        format!("Unknown skill {id}. Run 'skills' to find its ID.").into()
    })
}

fn visit(graph: &[Skill], id: u32, path: &mut Vec<u32>) -> Result<()> {
    if path.contains(&id) {
        return Ok(());
    }
    let item = skill(graph, id)?;
    if let Some(parent) = item.parent_id {
        visit(graph, parent, path)?;
    }
    path.push(id);
    Ok(())
}

fn path(graph: &[Skill], profile: &Profile) -> Result<Vec<u32>> {
    let targets: &[u32] = match profile.goal.as_str() {
        "api" => &[377, 10005],
        "cli" => &[10004],
        _ => return Err("Choose a goal with 'goal api' or 'goal cli'.".into()),
    };
    let mut path = Vec::new();
    for id in targets.iter().chain(&profile.added) {
        visit(graph, *id, &mut path)?;
    }
    path.retain(|id| !profile.removed.contains(id) && !profile.known.contains_key(id));
    Ok(path)
}

fn run() -> Result<()> {
    dotenvy::dotenv().ok();
    let mut graph: Vec<Skill> = serde_json::from_str(include_str!("../skills.json"))?;
    graph.extend(serde_json::from_str::<Vec<Skill>>(include_str!("../rust-skills.json"))?);
    let mut profile: Profile = match fs::read_to_string(STATE) {
        Ok(data) => serde_json::from_str(&data)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Profile::default(),
        Err(error) => return Err(error.into()),
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["skills"] => {
            for skill in &graph {
                println!("{} {}", skill.id, skill.name);
            }
            return Ok(());
        }
        ["profile"] => {
            println!("Experience: {}\nGoal: {}", profile.experience, profile.goal);
            for (id, level) in &profile.known {
                println!("{}: {level}", skill(&graph, *id)?.name);
            }
            return Ok(());
        }
        ["experience", experience] => profile.experience = (*experience).into(),
        ["goal", goal @ ("api" | "cli")] => {
            profile.goal = (*goal).into();
            println!("Goal updated. Completed skills carry forward. Run 'path' for the updated roadmap.");
        }
        ["know", id, level] => {
            let id = id.parse()?;
            skill(&graph, id)?;
            profile.known.insert(id, (*level).into());
        }
        ["add" | "remove", id] => {
            let id = id.parse()?;
            skill(&graph, id)?;
            let (include, exclude) = if args[0] == "add" {
                (&mut profile.added, &mut profile.removed)
            } else {
                (&mut profile.removed, &mut profile.added)
            };
            exclude.retain(|entry| *entry != id);
            if !include.contains(&id) {
                include.push(id);
            }
        }
        ["gaps" | "path"] => {
            let path = path(&graph, &profile)?;
            let mut next_shown = false;
            for id in path {
                let done = profile.completed.contains(&id);
                if args[0] == "gaps" && done {
                    continue;
                }
                let status = if done {
                    "done"
                } else if !next_shown && args[0] == "path" {
                    next_shown = true;
                    "next"
                } else {
                    "open"
                };
                println!("[{status}] {id} {}", skill(&graph, id)?.name);
            }
            if !next_shown && args[0] == "path" {
                println!("All steps on this path are complete.");
            }
            return Ok(());
        }
        ["done", id] => {
            let id = id.parse()?;
            if !path(&graph, &profile)?.contains(&id) {
                return Err("That skill is outside the current path.".into());
            }
            if !profile.completed.contains(&id) {
                profile.completed.push(id);
            }
            if let Some(next) = path(&graph, &profile)?
                .into_iter()
                .find(|id| !profile.completed.contains(id))
            {
                println!("Next: {next} {}", skill(&graph, next)?.name);
            } else {
                println!("Path complete.");
            }
        }
        ["practice", id] | ["practice", id, _] => {
            let id = id.parse()?;
            let name = &skill(&graph, id)?.name;
            let attempt = args.get(2).copied();
            if let Some(attempt) = attempt {
                profile.attempts.insert(id, attempt.to_owned());
                save(&profile)?;
            }
            tutor::practice(id, name, &profile, profile.attempts.get(&id).map(String::as_str));
            return Ok(());
        }
        _ => {
            println!("Commands: skills | profile | experience <text> | goal <api|cli> | know <id> <level>\n          gaps | add <id> | remove <id> | path | done <id> | practice <id> [prediction]");
            return Ok(());
        }
    }
    save(&profile)
}

fn save(profile: &Profile) -> Result<()> {
    fs::write(Path::new(STATE), serde_json::to_vec_pretty(profile)?)?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
