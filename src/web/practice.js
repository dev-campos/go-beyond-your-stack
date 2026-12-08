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

const lessonNav = document.querySelector(".lesson-links");
if (lessonNav) {
    const sections = Array.from(lessonNav.querySelectorAll("a"), (link) => ({
        link,
        panel: document.getElementById(link.hash.slice(1)),
    })).filter(({ panel }) => panel);
    let anchorScroll;
    let frame;

    function setCurrent(current) {
        for (const { link } of sections) {
            if (link === current) {
                link.setAttribute("aria-current", "location");
            } else {
                link.removeAttribute("aria-current");
            }
        }
    }

    function updateFromScroll() {
        frame = undefined;
        if (anchorScroll === window.scrollY) return;
        anchorScroll = undefined;
        const navBottom = Math.max(0, lessonNav.getBoundingClientRect().bottom);
        const readingLine = navBottom + (window.innerHeight - navBottom) / 3;
        const visible = sections.map(({ link, panel }) => ({
            link,
            bounds: panel.getBoundingClientRect(),
        })).filter(({ bounds }) => bounds.bottom > navBottom && bounds.top < window.innerHeight);
        const atBottom = window.scrollY > 0
            && window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 1;
        let current = visible[0];
        for (const section of visible) {
            if (!atBottom && section.bounds.top > readingLine) break;
            // The tutor and references share a row on desktop. Keep a direct link's selection there.
            if (section.bounds.top > current.bounds.top || section.link.hash === location.hash) {
                current = section;
            }
        }
        setCurrent(current?.link);
    }

    function updateFromUrl() {
        const target = sections.find(({ link }) => link.hash === location.hash);
        anchorScroll = target ? window.scrollY : undefined;
        if (target) {
            setCurrent(target.link);
        } else if (frame === undefined) {
            frame = requestAnimationFrame(updateFromScroll);
        }
    }

    new ResizeObserver(() => {
        // Reserve enough room for the nav even when the links wrap.
        document.documentElement.style.setProperty("--lesson-anchor-offset", `${lessonNav.offsetHeight + 12}px`);
        if (frame === undefined) frame = requestAnimationFrame(updateFromScroll);
    }).observe(lessonNav);
    window.addEventListener("scroll", () => {
        if (frame === undefined) frame = requestAnimationFrame(updateFromScroll);
    }, { passive: true });
    window.addEventListener("hashchange", updateFromUrl);
    window.addEventListener("pageshow", updateFromUrl);
    updateFromUrl();
}
