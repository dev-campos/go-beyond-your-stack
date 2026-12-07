const themeKey = "rust-roadmap-theme";
const themes = ["system", "light", "dark"];

function setTheme(theme) {
    if (theme === "system") {
        delete document.documentElement.dataset.theme;
    } else {
        document.documentElement.dataset.theme = theme;
    }
}

let theme = "system";
try {
    const saved = localStorage.getItem(themeKey);
    if (themes.includes(saved)) theme = saved;
} catch {
    // The current page still supports a theme when browser storage is unavailable.
}
setTheme(theme);

document.addEventListener("DOMContentLoaded", () => {
    const field = document.querySelector("[data-theme-field]");
    const picker = field.querySelector("select");
    picker.value = theme;
    field.hidden = false;
    picker.addEventListener("change", () => {
        theme = picker.value;
        setTheme(theme);
        try {
            localStorage.setItem(themeKey, theme);
        } catch {
            // Keep the selected theme for the current page.
        }
    });
});
