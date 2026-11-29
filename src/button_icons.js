// Decorate controls without changing their labels, accessible names, or handlers.
// One observer follows Dioxus updates and dynamic pen/eraser/lock states.
(() => {
    if (window.sakshamButtonIcons) return;
    const paths = {
        pen: 'm4 16-1 5 5-1L20 8l-4-4Z M14 6l4 4',
        eraser: 'm4 14 8-10a2 2 0 0 1 3 0l6 5a2 2 0 0 1 0 3l-7 8H9Z M8 9l9 8 M14 20h7',
        next: 'M5 12h14 M13 6l6 6-6 6',
        previous: 'M19 12H5 M11 6l-6 6 6 6',
        lock: 'M7 10V7a5 5 0 0 1 10 0v3 M5 10h14v11H5Z M12 14v3',
        unlock: 'M7 10V7a5 5 0 0 1 9-3 M5 10h14v11H5Z M12 14v3',
        undo: 'M8 5 3 10l5 5 M3 10h10a7 7 0 0 1 7 7',
        clear: 'M4 6h16 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7',
        check: 'm4 12 5 5L20 6',
        pause: 'M8 4v16 M16 4v16',
        play: 'm7 4 13 8-13 8Z',
        home: 'm3 10 9-8 9 8 M5 9v12h14V9 M9 21v-8h6v8',
        help: 'M9 8a3 3 0 1 1 5 2c-2 1-2 2-2 4 M12 18h.01 M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0',
        list: 'M8 5h13 M8 12h13 M8 19h13 M3 5h.01 M3 12h.01 M3 19h.01',
        save: 'M4 3h13l4 4v14H3V3Z M7 3v6h10V3 M7 21v-8h10v8',
        move: 'M12 2v20 M2 12h20 M8 6l4-4 4 4 M8 18l4 4 4-4 M6 8l-4 4 4 4 M18 8l4 4-4 4',
        plus: 'M12 4v16 M4 12h16',
        minus: 'M4 12h16',
        close: 'm5 5 14 14 M5 19 19 5',
        refresh: 'M20 7V2l-4 4a8 8 0 1 0 4 7 M20 7h-5',
        settings: 'M4 6h16 M4 12h16 M4 18h16 M8 3v6 M16 9v6 M9 15v6',
        eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12 M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0',
        sound: 'M3 9h4l5-5v16l-5-5H3Z M16 8a6 6 0 0 1 0 8 M19 5a10 10 0 0 1 0 14'
    };
    function kind(button) {
        const tool = button.dataset.inkTool || button.dataset.pencilAction;
        if (tool && paths[tool]) return tool;
        if (button.hasAttribute('data-undo')) return 'undo';
        if (button.hasAttribute('data-clear')) return 'clear';
        if (button.hasAttribute('data-done')) return 'check';
        if (button.closest('.answers,.worksheet-choices,.picture-choices,.letter-picker,.keypad,.subject-cards,.daily-goals') || button.hasAttribute('data-day')) return '';
        const label = button.textContent.trim();
        // Back/home and zoom already use recognizable icon glyphs.
        if (/^[‹⌂]/u.test(label) || /^[+−-]$/u.test(label)) return '';
        const rules = [
            [/^(Unlock exercise|अभ्यास का ताला खोलें)$/u,'unlock'],
            [/^(Lock exercise|अभ्यास लॉक करें)$/u,'lock'],
            [/^(Next|अगला|आगे)(\b| ·|$)/u,'next'],
            [/^(Previous|पिछला)(\b|$)/u,'previous'],
            [/^(Undo|पिछला निशान हटाएँ|एक रेखा हटाओ)/u,'undo'],
            [/^(Clear|इस अभ्यास को साफ करें|फिर से लिखो)/u,'clear'],
            [/^(Start|Continue|Resume|शुरू|जारी|अभ्यास जारी|पढ़ लिया|सुन लिया|I listened|I.ve read)/u,'play'],
            [/^(Take a break|Break|थोड़ा आराम|आराम)/u,'pause'],
            [/^(Check|Mark complete|Done|हो गया|जाँचो|पूरा चिह्नित|बात हो गई)/u,'check'],
            [/^(‹|Back|वापस)/u,'previous'],
            [/^(⌂|Home|Subjects|विषय)/u,'home'],
            [/^(Retry save|Try saving|Save|फिर सहेजें|सहेज)/u,'save'],
            [/^(Show choices|Choose an answer|विकल्प देखो|जवाब चुनो)/u,'list'],
            [/^(I need a hint|Help|संकेत चाहिए|मदद)/u,'help'],
            [/^(Write your answer|Draw with pen|लिखकर बताओ|पेन से लिखें)/u,'pen'],
            [/^(Move page|पन्ना खिसकाएँ)/u,'move'],
            [/^(All pages|सभी पन्ने)/u,'list'],
            [/^(Cancel|Close|रद्द|बंद)/u,'close'],
            [/^(Try again|Practise again|फिर से अभ्यास|फिर कोशिश)/u,'refresh'],
            [/^(For parents|बड़ों के लिए)/u,'settings'],
            [/^(Hide|Show picture|तस्वीर छिपाएँ)/u,'eye'],
            [/^(Listen again|फिर सुनो)/u,'sound'],
            [/^\+$/u,'plus'], [/^[−-]$/u,'minus']
        ];
        return rules.find(([pattern]) => pattern.test(label))?.[1] || '';
    }
    // Masks add no DOM children, so Dioxus retains sole ownership of button
    // content. They also leave accessible names and keyboard behavior intact.
    const style = document.createElement('style');
    style.id = 'saksham-control-icons';
    style.textContent = 'button[data-control-icon]::before{content:"";display:inline-block;width:1.2em;height:1.2em;margin-inline-end:.45em;vertical-align:-.23em;background:currentColor;mask:var(--control-icon) center/contain no-repeat;-webkit-mask:var(--control-icon) center/contain no-repeat;pointer-events:none}' +
        Object.entries(paths).map(([name,d]) => {
            const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${d}"/></svg>`;
            return `button[data-control-icon="${name}"]{--control-icon:url("data:image/svg+xml,${encodeURIComponent(svg)}")}`;
        }).join('');
    document.head.append(style);
    function decorate(button) {
        const name = kind(button);
        if (!name) { if (button.dataset.controlIcon) delete button.dataset.controlIcon; return; }
        if (button.dataset.controlIcon !== name) button.dataset.controlIcon = name;
    }
    let pending = false;
    function schedule() {
        if (pending) return;
        pending = true;
        queueMicrotask(() => { pending = false; document.querySelectorAll('button').forEach(decorate); });
    }
    const observer = new MutationObserver(schedule);
    observer.observe(document.body,{childList:true,subtree:true,characterData:true,attributes:true,attributeFilter:['data-ink-tool','data-pencil-action']});
    window.sakshamButtonIcons = observer;
    schedule();
})();
