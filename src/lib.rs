#[path = "web/graph.rs"]
pub mod graph;

#[derive(Clone, Copy)]
pub enum PracticeRubric {
    Cli,
    Browser,
    Placement,
}

impl PracticeRubric {
    pub fn instructions(self) -> &'static str {
        let heading = match self {
            Self::Cli => "## CLI coaching\n",
            Self::Browser => "## Browser answer grading\n",
            Self::Placement => "## Transferable skill placement\n",
        };
        include_str!("../tutor/practice.md")
            .split_once(heading)
            .expect("practice rubric section exists")
            .1
            .split("\n## ")
            .next()
            .unwrap_or_default()
            .trim()
    }
}

#[cfg(test)]
mod tests {
    use super::PracticeRubric;

    #[test]
    fn tutor_modes_receive_only_their_own_instructions() {
        let cli = PracticeRubric::Cli.instructions();
        let browser = PracticeRubric::Browser.instructions();
        let placement = PracticeRubric::Placement.instructions();
        assert!(cli.contains("End with one small variation"));
        assert!(!cli.contains("JSON object"));
        assert!(browser.contains("Grade the meaning"));
        assert!(!browser.contains("Pass only if every answer"));
        assert!(placement.contains("Pass only if every answer"));
        assert!(!placement.contains("End with one small variation"));
    }
}
