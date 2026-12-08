for (const form of document.querySelectorAll("[data-tutor-request]")) {
    const button = form.querySelector("button[type=submit]");
    const label = form.querySelector("[data-tutor-label]");
    const status = form.querySelector("[data-tutor-status]");
    const idleLabel = label.textContent;

    form.addEventListener("submit", (event) => {
        if (button.disabled) {
            event.preventDefault();
            return;
        }

        button.disabled = true;
        label.textContent = "Tutor is checking…";
        status.textContent = "Waiting for tutor feedback.";
    });

    window.addEventListener("pageshow", (event) => {
        if (event.persisted || button.disabled) {
            button.disabled = false;
            label.textContent = idleLabel;
            status.textContent = "";
        }
    });
}

const goalPicker = document.querySelector("[data-refresh-goal] select[name=goal]");
goalPicker?.addEventListener("change", () => goalPicker.form.requestSubmit());
