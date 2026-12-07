#[path = "web/graph.rs"]
pub mod graph;

#[derive(Clone, Copy)]
pub enum PracticeRubric {
    Cli,
    Browser,
    Placement,
}

impl PracticeRubric {
    pub fn instructions(self) -> String {
        self.extract(include_str!("../tutor/practice.md"))
    }

    fn extract(self, source: &str) -> String {
        let heading = match self {
            Self::Cli => "## CLI coaching",
            Self::Browser => "## Browser answer grading",
            Self::Placement => "## Transferable skill placement",
        };
        let mut lines = source.lines();
        lines
            .find(|line| *line == heading)
            .expect("practice rubric section exists");
        lines
            .take_while(|line| !line.starts_with("## "))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_owned()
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

    #[test]
    fn rubric_parsing_accepts_lf_and_crlf() {
        let unix = include_str!("../tutor/practice.md").replace("\r\n", "\n");
        let windows = unix.replace('\n', "\r\n");
        for rubric in [
            PracticeRubric::Cli,
            PracticeRubric::Browser,
            PracticeRubric::Placement,
        ] {
            assert_eq!(rubric.extract(&unix), rubric.extract(&windows));
        }
    }
}
