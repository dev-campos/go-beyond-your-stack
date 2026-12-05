use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
pub struct Skill {
    pub id: u32,
    pub name: String,
    parent_id: Option<u32>,
}

pub const TRANSFERABLE: [u32; 3] = [221, 377, 256];
const OPTIONAL: [(u32, &str); 7] = [
    (233, "git"),
    (74, "postman"),
    (10010, "iterators"),
    (10011, "patterns"),
    (10012, "modules"),
    (10013, "cargo-targets"),
    (10014, "cargo-workspaces"),
];

fn optional_lessons() -> impl Iterator<Item = (u32, &'static str)> {
    OPTIONAL
        .into_iter()
        .chain(super::course::depth::SKILLS.iter().copied())
}

pub fn optional_skills() -> impl Iterator<Item = u32> {
    optional_lessons().map(|(id, _)| id)
}
pub const CURRICULUM: [(u32, &str); 9] = [
    (10001, "setup"),
    (10006, "bindings"),
    (10002, "ownership"),
    (10007, "borrowing"),
    (10003, "errors"),
    (10004, "cli"),
    (10005, "handler"),
    (10008, "create"),
    (10009, "list"),
];

#[derive(Clone, Copy, Default)]
pub enum Goal {
    #[default]
    Api,
    Fundamentals,
    Cli,
}

impl Goal {
    pub const ALL: [Self; 3] = [Self::Api, Self::Fundamentals, Self::Cli];

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|goal| goal.value() == value)
    }

    pub fn value(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Fundamentals => "fundamentals",
            Self::Cli => "cli",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Api => "Build a Rust to-do API",
            Self::Fundamentals => "Learn Rust fundamentals",
            Self::Cli => "Build a Rust command-line tool",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Api => "Learn the basics, then read, create, and list tasks through an HTTP API.",
            Self::Fundamentals => "Get comfortable with functions, ownership, borrowing, and handling errors.",
            Self::Cli => "Use Rust to read a command-line argument and return a useful result or usage error.",
        }
    }

    pub fn targets(self) -> &'static [u32] {
        match self {
            Self::Api => &[10009],
            Self::Fundamentals => &[10007, 10003],
            Self::Cli => &[10004],
        }
    }
}

pub struct Graph(BTreeMap<u32, Skill>);

impl Graph {
    pub fn load() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let base: Vec<Skill> = serde_json::from_str(include_str!("../../skills.json"))?;
        let rust: Vec<Skill> = serde_json::from_str(include_str!("../../rust-skills.json"))?;
        let mut skills = BTreeMap::new();
        for skill in base.into_iter().chain(rust) {
            if skills.insert(skill.id, skill).is_some() {
                return Err("Duplicate skill ID".into());
            }
        }
        Ok(Self(skills))
    }

    pub fn name(&self, id: u32) -> &str {
        self.0
            .get(&id)
            .map_or("Unknown skill", |skill| skill.name.as_str())
    }

    pub fn prerequisites(&self, id: u32) -> Vec<u32> {
        let mut parents: Vec<_> = self
            .0
            .get(&id)
            .and_then(|skill| skill.parent_id)
            .into_iter()
            .collect();
        match id {
            256 => parents.clear(), // JSON can be demonstrated independently of JavaScript.
            10004 => parents.push(10002),
            10005 => parents.extend([10006, 256]),
            10008 => parents.push(10003),
            10009 => parents.push(10007),
            _ => {}
        }
        parents
    }

    pub fn required(&self, goal: Goal) -> BTreeSet<u32> {
        let mut result = BTreeSet::new();
        let mut pending = goal.targets().to_vec();
        while let Some(id) = pending.pop() {
            if result.insert(id) {
                pending.extend(self.prerequisites(id));
            }
        }
        result
    }
}

pub fn lesson_slug(id: u32) -> Option<&'static str> {
    CURRICULUM
        .iter()
        .find(|(skill, _)| *skill == id)
        .map(|(_, slug)| *slug)
}

pub fn lesson_skill(slug: &str) -> Option<u32> {
    CURRICULUM
        .iter()
        .find(|(_, lesson)| *lesson == slug)
        .map(|(skill, _)| *skill)
        .or_else(|| {
            optional_lessons()
                .find(|(_, lesson)| *lesson == slug)
                .map(|(id, _)| id)
        })
}

pub fn optional_slug(id: u32) -> Option<&'static str> {
    optional_lessons()
        .find(|(skill, _)| *skill == id)
        .map(|(_, slug)| slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_tracks_use_distinct_graph_skills_and_advisory_prerequisites() {
        let graph = Graph::load().unwrap();
        for (_, lessons) in super::super::course::depth::TRACKS.iter().take(8) {
            let [basic, advanced, expert] = lessons else {
                panic!("a core subject requires three lessons");
            };
            let basic_id = lesson_skill(basic).unwrap();
            let advanced_id = lesson_skill(advanced).unwrap();
            let expert_id = lesson_skill(expert).unwrap();
            assert_eq!(graph.prerequisites(advanced_id), [basic_id]);
            assert_eq!(graph.prerequisites(expert_id), [advanced_id]);
            assert!(Goal::ALL
                .into_iter()
                .all(|goal| !graph.required(goal).contains(&expert_id)));
            assert_eq!(optional_slug(advanced_id), Some(*advanced));
            assert_eq!(optional_slug(expert_id), Some(*expert));
        }
    }

    #[test]
    fn api_goal_reaches_the_curriculum_and_transferable_skills() {
        let graph = Graph::load().unwrap();
        let expected: BTreeSet<_> = CURRICULUM
            .iter()
            .filter(|(_, slug)| *slug != "cli")
            .map(|(id, _)| *id)
            .chain(TRANSFERABLE)
            .collect();
        assert_eq!(graph.required(Goal::Api), expected);
        assert_eq!(graph.prerequisites(10008), [10005, 10003]);
        assert_eq!(graph.prerequisites(10009), [10008, 10007]);
    }

    #[test]
    fn fundamentals_and_cli_have_distinct_paths() {
        let graph = Graph::load().unwrap();
        assert_eq!(
            graph.required(Goal::Fundamentals),
            BTreeSet::from([10001, 10002, 10003, 10006, 10007])
        );
        assert_eq!(
            graph.required(Goal::Cli),
            BTreeSet::from([10001, 10002, 10003, 10004, 10006])
        );
    }
}
