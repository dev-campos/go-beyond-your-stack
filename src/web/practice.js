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

const generator = document.querySelector("[data-generate-lesson]");
if (generator) {
    const button = generator.querySelector("button[type=submit]");
    const label = generator.querySelector("[data-tutor-label]");
    const status = generator.querySelector("[data-tutor-status]");
    const error = document.querySelector("[data-generator-error]");
    const idleLabel = label.textContent;
    const previewError = "Could not load the lesson preview. Try generating it again.";

    function setGenerating(pending) {
        button.disabled = pending;
        label.textContent = pending ? "Generating lesson…" : idleLabel;
        status.textContent = pending ? "Waiting for the lesson preview." : "";
    }

    generator.addEventListener("submit", async (event) => {
        event.preventDefault();
        if (button.disabled) return;
        error.hidden = true;
        error.textContent = "";
        setGenerating(true);

        try {
            const response = await fetch(generator.action, {
                method: "POST",
                headers: { Accept: "application/json" },
                body: new URLSearchParams(new FormData(generator)),
            });
            const result = await response.json();
            if (response.ok && result.location) {
                window.location.assign(result.location);
                return;
            }
            error.textContent = result.error || previewError;
        } catch {
            error.textContent = previewError;
        }
        error.hidden = false;
        setGenerating(false);
    });

    window.addEventListener("pageshow", () => setGenerating(false));
}
