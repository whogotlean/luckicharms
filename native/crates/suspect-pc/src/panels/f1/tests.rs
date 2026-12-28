use super::*;

/// One picture as a PNG file, over a grey that stands for the game.
fn png(path: &Path, output: [u32; 2], pane: &crate::panels::Pane) {
    let [w, h] = output;
    let mut rows = Vec::new();
    for y in 0..h {
        rows.push(0u8);
        for x in 0..w {
            let (px, py) = (x.wrapping_sub(pane.at[0]), y.wrapping_sub(pane.at[1]));
            let texel = if px < pane.size[0] && py < pane.size[1] { pane.texels[(py * pane.size[0] + px) as usize] } else { 0 };
            let under = 96 * (255 - (texel >> 24)) / 255;
            rows.extend([16, 8, 0].map(|at| ((texel >> at & 255) + under).min(255) as u8));
        }
    }
    let crc = |bytes: &[u8]| {
        !bytes.iter().fold(!0u32, |c, &b| (0..8).fold(c ^ u32::from(b), |c, _| if c & 1 != 0 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }))
    };
    let (a, b) = rows.iter().fold((1u32, 0u32), |(a, b), &v| ((a + u32::from(v)) % 65521, (b + (a + u32::from(v)) % 65521) % 65521));
    let mut packed = vec![0x78, 1];
    let last = rows.chunks(65535).count() - 1;
    for (i, part) in rows.chunks(65535).enumerate() {
        packed.push(u8::from(i == last));
        packed.extend((part.len() as u16).to_le_bytes());
        packed.extend((!(part.len() as u16)).to_le_bytes());
        packed.extend(part);
    }
    packed.extend((b << 16 | a).to_be_bytes());
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let head = [&w.to_be_bytes()[..], &h.to_be_bytes(), &[8, 2, 0, 0, 0]].concat();
    for (kind, data) in [(b"IHDR", head), (b"IDAT", packed), (b"IEND", Vec::new())] {
        let chunk = [&kind[..], &data].concat();
        file.extend((data.len() as u32).to_be_bytes());
        file.extend(&chunk);
        file.extend(crc(&chunk).to_be_bytes());
    }
    std::fs::write(path, file).unwrap();
}

/// The menu as it stands, painted for `output`, as `name`.png in `to`: the part of the output it is on and a little around it, over
/// squares of two greys that stand for the game (what lets it through is seen). `through`: all that lets it through in one loud colour.
fn shot(to: &Path, name: &str, output: [u32; 2], through: bool) {
    look::show(state().as_ref().unwrap());
    let pane = overlay::painted((output[0], output[1])).expect("the menu can be painted");
    let (x0, y0) = (pane.at[0].saturating_sub(24), pane.at[1].saturating_sub(24));
    let (x1, y1) = ((pane.at[0] + pane.size[0] + 24).min(output[0]), (pane.at[1] + pane.size[1] + 24).min(output[1]));
    let mut rgb = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 3) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let (px, py) = (x.wrapping_sub(pane.at[0]), y.wrapping_sub(pane.at[1]));
            let texel = if px < pane.size[0] && py < pane.size[1] { pane.texels[(py * pane.size[0] + px) as usize] } else { 0 };
            let texel = if through && px < pane.size[0] && py < pane.size[1] && texel >> 24 != 255 { 0xffff_00ff } else { texel };
            let game: [u32; 3] = if (x / 48 + y / 48) % 2 == 0 { [104, 124, 140] } else { [176, 156, 124] };
            let seen = 255 - (texel >> 24);
            rgb.extend([16, 8, 0].iter().zip(game).map(|(at, under)| ((texel >> at & 255) + under * seen / 255).min(255) as u8));
        }
    }
    std::fs::write(to.join(format!("{name}.png")), crate::render::pictures::png([x1 - x0, y1 - y0], &rgb)).unwrap();
}

/// Pictures of the menu in all it can look like, into `to` (`SUSPECT_NATIVE_TEST_MENU_SHOTS`; part of the test below, where the menu is open).
/// `SUSPECT_NATIVE_TEST_MENU_ONLY` names the parts wanted, with commas between them (none: all).
fn shots(to: &Path, panels: &mut crate::panels::Panels) {
    use crate::panels::Event;
    const HD: [u32; 2] = [1920, 1080];
    const UHD: [u32; 2] = [3840, 2160];
    std::fs::create_dir_all(to).unwrap();
    let press = |what| {
        input_with_state(what, 0, &[]);
        input_with_state(0, 0, &[]);
    };
    let key = |vk: u8| {
        input_with_state(0, 0, &[vk]);
        input_with_state(0, 0, &[]);
    };
    let kept = |key: &str, value: Option<&str>| {
        menu::set_value(state().as_mut().unwrap(), key, value);
    };
    let page = || look::page_now(state().as_ref().unwrap());
    let speak = |tag: &str| {
        let language = state().as_ref().unwrap().opts.iter().position(|o| o.def.key == "language").unwrap();
        let choice = SETTINGS[language].choices.iter().position(|c| c.text == tag);
        assert!(choice.is_some(), "{tag}");
        menu::change(state().as_mut().unwrap(), language, choice);
    };
    // Every tab of a view, from the first and back at it: `name`-tabNN at each of `outputs`.
    let tabs = |name: &str, outputs: &[[u32; 2]]| {
        let first = page();
        for n in 0..24 {
            for output in outputs {
                shot(to, &format!("{name}-tab{n:02}-{}", output[1]), *output, false);
            }
            press(NEXT_PAGE);
            if page() == first {
                break;
            }
        }
    };
    // (A part begins with the menu open, whatever the one before it left.)
    let only = |what: &str| {
        if !menu_open() {
            press(TOGGLE);
        }
        std::env::var("SUSPECT_NATIVE_TEST_MENU_ONLY").map_or(true, |said| said.split(',').any(|part| part == what))
    };

    if only("tabs") {
        for tag in ["en", "es"] {
            speak(tag);
            tabs(tag, &[HD, UHD]);
        }
        speak("en");
    }
    if only("expert") {
        look::toggle_expert(state().as_mut().unwrap());
        for tag in ["es", "de", "ru"] {
            speak(tag);
            tabs(&format!("{tag}-expert"), &[HD]);
        }
        speak("en");
        tabs("expert", &[HD]);
        // A long list, scrolled, and a row whose value is being chosen.
        press(NEXT_PAGE);
        for _ in 0..14 {
            press(DOWN);
        }
        shot(to, "expert-scrolled-1080", HD, false);
        shot(to, "expert-scrolled-2160", UHD, false);
        press(CONFIRM);
        shot(to, "expert-choosing-1080", HD, false);
        press(BACK);
        // The bar under the list: the keys on it, and a menu of it open.
        for _ in 0..40 {
            press(UP);
            if state().as_ref().unwrap().menu.look.bar.is_some() {
                break;
            }
        }
        shot(to, "expert-bar-1080", HD, false);
        press(LEFT);
        press(LEFT);
        press(LEFT);
        press(CONFIRM);
        shot(to, "expert-bar-menu-1080", HD, false);
        press(BACK);
        press(UP);
        // (The keys are on the list again before the view changes under them.)
        state().as_mut().unwrap().menu.look.bar = None;
        look::toggle_expert(state().as_mut().unwrap());
    }
    if only("simple") {
        // The simple view: a row whose value is being chosen, the footer with the keys on it and its menu, and the question.
        press(NEXT_PAGE);
        for _ in 0..4 {
            press(DOWN);
        }
        shot(to, "en-row-1080", HD, false);
        press(CONFIRM);
        shot(to, "en-choosing-1080", HD, false);
        shot(to, "en-choosing-2160", UHD, false);
        if state().as_ref().unwrap().menu.look.choosing.is_some() {
            press(BACK);
        }
        // (Up from the list's head is the switch, and up from that the footer.)
        for _ in 0..40 {
            press(UP);
            if matches!(state().as_ref().unwrap().menu.look.shortcut, Some(overlay::dmenu::Hit::Bar(_))) {
                break;
            }
        }
        shot(to, "en-footer-save-1080", HD, false);
        press(LEFT);
        shot(to, "en-footer-1080", HD, false);
        press(RIGHT);
        press(RIGHT);
        press(CONFIRM);
        shot(to, "en-footer-menu-1080", HD, false);
        press(BACK);
        press(DOWN);
        press(RESET_ALL);
        shot(to, "en-question-1080", HD, false);
        press(BACK);
        press(PREV_PAGE);
        // The search, with words in it.
        let mut hears = |event| panels.turn(Some(event), std::time::Instant::now());
        hears(Event::Key { vk: 0xBF, down: true });
        hears(Event::Key { vk: 0xBF, down: false });
        hears(Event::Text("shadow".into()));
        shot(to, "en-search-1080", HD, false);
        hears(Event::Key { vk: 0x1B, down: true });
        hears(Event::Key { vk: 0x1B, down: false });
    }
    if only("tools") {
        // The tools, which are a page of their own: each of their tabs (the last is About, with the credits).
        for tag in ["en", "es"] {
            speak(tag);
            key(0x54);
            for n in 0..5 {
                shot(to, &format!("{tag}-tools-tab{n:02}-1080"), HD, false);
                if n == 4 {
                    shot(to, &format!("{tag}-about-2160"), UHD, false);
                }
                press(NEXT_PAGE);
            }
            key(0x54);
        }
        speak("en");
    }
    if only("layout") {
        press(NEXT_PAGE);
        // The column at either edge, and the box in the middle; on every output.
        for (layout, name) in [(Some("left"), "left"), (Some("right"), "right")] {
            kept("menu_layout", layout);
            for output in [HD, UHD, [2560, 1440]] {
                shot(to, &format!("dock-{name}-{}", output[1]), output, false);
            }
        }
        kept("menu_layout", Some("left"));
        speak("es");
        shot(to, "dock-left-es-1080", HD, false);
        press(NEXT_PAGE);
        shot(to, "dock-left-es-tab02-1080", HD, false);
        press(PREV_PAGE);
        speak("en");
        kept("menu_layout", None);
        for output in [[1280, 720], [2560, 1440], [3440, 1440]] {
            shot(to, &format!("size-{}x{}", output[0], output[1]), output, false);
        }
        // Moved from the middle: into the lower left corner of the picture.
        let (x, y) = overlay::menu_position();
        overlay::set_menu_position(0, 100);
        shot(to, "moved-1080", HD, false);
        let pane = overlay::painted((HD[0], HD[1])).unwrap();
        assert_eq!((pane.at[0], pane.at[1] + pane.size[1]), (0, HD[1]));
        overlay::set_menu_position(x, y);
        // The five sizes of the text.
        for size in ["xsmall", "small", "medium", "large", "xlarge"] {
            kept("text", Some(size));
            shot(to, &format!("text-{size}-1080"), HD, false);
        }
        kept("text", Some("xlarge"));
        shot(to, "text-xlarge-2160", UHD, false);
        kept("menu_layout", Some("left"));
        shot(to, "text-xlarge-dock-1080", HD, false);
        kept("menu_layout", None);
        kept("text", None);
        // How much of the game its ground lets through: nothing, the default, nearly all; and what lets it through, in one colour.
        let before = menu::see(state().as_ref().unwrap());
        for see in [0, 20, 80] {
            menu::set_see(state().as_mut().unwrap(), see);
            shot(to, &format!("see-{see:02}-1080"), HD, false);
            shot(to, &format!("see-{see:02}-1080-through"), HD, true);
        }
        menu::set_see(state().as_mut().unwrap(), 80);
        press(PREV_PAGE);
        shot(to, "see-80-quick-1080-through", HD, true);
        press(NEXT_PAGE);
        menu::set_see(state().as_mut().unwrap(), before);
        press(PREV_PAGE);
    }
    if only("languages") {
        for tag in ["de", "ru", "zh-CN", "pl", "pt-BR"] {
            speak(tag);
            shot(to, &format!("{tag}-tab00-1080"), HD, false);
            press(NEXT_PAGE);
            shot(to, &format!("{tag}-tab01-1080"), HD, false);
            press(NEXT_PAGE);
            shot(to, &format!("{tag}-tab02-1080"), HD, false);
            press(PREV_PAGE);
            press(PREV_PAGE);
        }
        speak("de");
        kept("menu_layout", Some("left"));
        shot(to, "de-dock-1080", HD, false);
        kept("menu_layout", None);
        key(0x54);
        shot(to, "de-tools-1080", HD, false);
        key(0x54);
        speak("en");
    }
    look::show(state().as_ref().unwrap());
}

#[test]
fn the_pacing_row_shows_what_the_variable_makes_the_program_do() {
    let row = &extra::STARTS[extra::start("fg_backend").unwrap()];
    let shows = |variable, kept| row.values[extra::shown_of(row, variable, kept)].0;
    assert_eq!(["ngx", "suspect", "sl", "Streamline"].map(|v| shows(Some(v), 0)), ["suspect", "suspect", "streamline", "streamline"]);
    // Whatever else is said there leaves it to the program, also over what is kept.
    assert_eq!(["auto", "x"].map(|v| shows(Some(v), 2)), ["auto", "auto"]);
    assert_eq!([0, 1, 2].map(|kept| shows(None, kept)), ["auto", "suspect", "streamline"]);
}

/// Nothing chosen is DLSS here, and nothing else.
#[test]
fn who_generates_frames_is_in_the_simple_view_once_it_was_chosen() {
    use super::look::simple;
    assert!(simple("frame_generator", true) && !simple("frame_generator", false));
    assert!(simple("frame_generation", false) && !simple("fsr4_int8", true));
}

#[test]
fn the_help_names_only_what_makes_pictures_here() {
    for key in ["upscaler", "frame_generation", "frame_generator"] {
        let def = SETTINGS.iter().find(|def| def.key == key).unwrap();
        for text in [menu::setting_about(def), def.about] {
            assert!(text.contains("DLSS") && !text.contains("MVFG") && !text.contains("DittoSR"), "{key}: {text}");
        }
    }
}

#[test]
fn the_frame_generator_by_itself_is_named() {
    i18n::initialize(Some("en"));
    let opt = |key| Opt { def: SETTINGS.iter().find(|def| def.key == key).unwrap(), wanted: None, running: None, title: None, env: None, ready: true };
    let text = opt("frame_generator").display_text(None).to_lowercase();
    assert!(text.contains("dlss") && !text.contains("fsr"), "{text}");
    assert!(opt("upscaler").display_text(None).to_lowercase().contains("fsr"));
    assert_eq!(opt("frame_generation").def.target.layer_default(), Some("off"));
}

/// (Part of the test below: the menu is open.)
fn words_of_an_input_method_reach_the_search(panels: &mut crate::panels::Panels) {
    use crate::panels::Event;
    let option = |key: &str| state().as_ref().unwrap().opts.iter().position(|o| o.def.key == key).unwrap();
    let language = option("language");
    let speak = |tag| {
        let choice = SETTINGS[language].choices.iter().position(|c| c.text == tag);
        menu::change(state().as_mut().unwrap(), language, choice);
        assert_eq!(i18n::language(), tag);
    };
    let mut hears = |event| panels.turn(Some(event), std::time::Instant::now());
    let words = |text: &str| Event::Text(text.into());
    let box_has = || look::searched(state().as_ref().unwrap());
    let found = || look::found(state().as_ref().unwrap());

    speak("zh-CN");
    let name = menu::setting_label(&SETTINGS[option("crowd_density")]).to_owned();
    assert!(!name.is_ascii(), "{name}");
    // Nobody asked for words: the window's input method stays away, and what comes all the same goes nowhere.
    hears(words(&name));
    assert_eq!((box_has(), takes_text()), (None, false));
    hears(Event::Key { vk: 0xBF, down: true });
    hears(Event::Key { vk: 0xBF, down: false });
    assert_eq!((box_has().as_deref(), takes_text()), (Some(""), true));
    // Word by word, as they are finished; a wide space is a space.
    let (first, rest) = name.split_at(name.chars().next().unwrap().len_utf8());
    hears(words(first));
    assert!(found().contains(&name), "{:?}", found());
    hears(words(rest));
    hears(words("\u{3000}"));
    assert_eq!(box_has(), Some(format!("{} ", name.to_lowercase())));
    assert!(found().contains(&name) && found().len() < 6, "{:?}", found());
    // What was typed before the method was done with it comes as plain letters, and finds the English names.
    for _ in 0..32 {
        hears(Event::Key { vk: 0x08, down: true });
        hears(Event::Key { vk: 0x08, down: false });
    }
    assert_eq!(box_has().as_deref(), Some(""));
    hears(words("Crowd"));
    assert!(box_has().as_deref() == Some("crowd") && found().contains(&name), "{:?}", found());
    hears(Event::Key { vk: 0x1B, down: true });
    hears(Event::Key { vk: 0x1B, down: false });
    assert!(box_has().is_none() && !takes_text() && menu_open());
    speak("en");
}

/// (The menu and its settings are there once in a program, so all of it is one test.)
#[test]
fn the_menu_opens_changes_what_it_shows_and_closes() {
    let folder = std::env::temp_dir().join(format!("hustler-menu-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("menu_style.ini"), "language = en\n").unwrap();
    let file = folder.join("settings.ini");
    crate::settings::load(file.clone());
    load(file.clone());
    let output = [2560, 1440];
    let press = |what| {
        input_with_state(what, 0, &[]);
        input_with_state(0, 0, &[])
    };
    assert!(!input_with_state(0, 0, &[]) && overlay::painted((output[0], output[1])).is_none());
    assert!(press(TOGGLE) && menu_open());

    let pictures = std::env::var_os("SUSPECT_NATIVE_TEST_PICTURES").map(PathBuf::from);
    for page in 0..12 {
        let pane = overlay::painted((output[0], output[1])).expect("the menu can be painted");
        assert!(pane.texels.iter().any(|t| t >> 24 == 255) && pane.at[0] + pane.size[0] <= output[0] && pane.at[1] + pane.size[1] <= output[1]);
        if let Some(to) = &pictures {
            png(&to.join(format!("menu-{page:02}.png")), output, &pane);
            // (Where it is asked for, also with all that lets the game through in one loud colour: what is and what is not is seen at once.)
            if std::env::var_os("SUSPECT_NATIVE_TEST_SEEN_THROUGH").is_some() {
                let texels = pane.texels.iter().map(|&t| if t >> 24 == 255 { t } else { 0xffff_00ff }).collect();
                png(&to.join(format!("menu-{page:02}-through.png")), output, &crate::panels::Pane { at: pane.at, size: pane.size, texels });
            }
        }
        press(NEXT_PAGE);
    }

    // A key that goes down and up at once counts once, however long nobody looks.
    let mut panels = crate::panels::Panels::default();
    words_of_an_input_method_reach_the_search(&mut panels);
    let mut key = |vk, down| panels.turn(Some(crate::panels::Event::Key { vk, down }), std::time::Instant::now());
    let page = || look::page_now(state().as_ref().unwrap());
    let before = page();
    key(0x22, true);
    key(0x22, false);
    assert_eq!(page(), before + 1);
    key(0x21, true);
    key(0x21, false);
    assert_eq!(page(), before);

    // What is chosen in it is in the settings, and in their file.
    let option = |key: &str| state().as_ref().unwrap().opts.iter().position(|o| o.def.key == key).unwrap();
    let kept = || std::fs::read_to_string(&file).unwrap();
    let crowd = option("crowd_density");
    menu::change(state().as_mut().unwrap(), crowd, Some(0));
    let word = SETTINGS[crowd].choices[0].text;
    assert!(kept().contains(&format!("crowd_density = {word}")), "{}", kept());
    let row = extra::start("vignette").unwrap();
    let before = extra::current(state().as_ref().unwrap(), row);
    extra::set(state().as_mut().unwrap(), row, 1 - before);
    assert_eq!(extra::current(state().as_ref().unwrap(), row), 1 - before);
    // Raw reflections do nothing without Ray Reconstruction, so they take it with them; off, they leave it.
    let [rr, raw] = ["ray_reconstruction", "rr_raw"].map(|key| extra::start(key).unwrap());
    let both = || [rr, raw].map(|row| extra::current(state().as_ref().unwrap(), row));
    assert_eq!(both(), [0, 0]);
    extra::pick(state().as_mut().unwrap(), raw, 1);
    assert_eq!(both(), [1, 1]);
    assert!(kept().contains("ray_reconstruction = on") && kept().contains("rr_raw = on"), "{}", kept());
    extra::pick(state().as_mut().unwrap(), raw, 0);
    assert_eq!(both(), [1, 0]);
    extra::pick(state().as_mut().unwrap(), rr, 0);
    assert_eq!(both(), [0, 0]);
    for (page, row, why) in look::dim_rows(state().as_ref().unwrap()) {
        println!("dim: {page} / {row}: {why}");
    }
    // The words for a changed view: there by themselves, gone at once and at the next start if the player wants none, and there again.
    let words = || [true, false].map(crate::settings::words_for_the_view);
    let notice = extra::start("view_notice").unwrap();
    assert!(base::ready::not_ready(state().as_ref().unwrap(), look::Item::Start(notice)).is_none());
    let menus = || std::fs::read_to_string(folder.join("menu_style.ini")).unwrap();
    base::begin::rows(&file);
    assert_eq!(words(), [Some("First person"), Some("Third person")]);
    extra::set(state().as_mut().unwrap(), notice, 1);
    assert!(words() == [None; 2] && menus().contains("view_notice = 0"), "{}", menus());
    crate::settings::say_the_view(true);
    base::begin::rows(&file);
    assert_eq!(words(), [None; 2]);
    extra::set(state().as_mut().unwrap(), notice, 0);
    assert!(words()[0].is_some());
    base::begin::rows(&file);
    assert!(words()[0].is_some());
    // The language of its texts is chosen in it, and kept.
    let language = option("language");
    let german = SETTINGS[language].choices.iter().position(|c| c.text == "de");
    menu::change(state().as_mut().unwrap(), language, german);
    assert_eq!(i18n::language(), "de");
    assert!(std::fs::read_to_string(folder.join("menu_style.ini")).unwrap().contains("language = de"));
    let english = SETTINGS[language].choices.iter().position(|c| c.text == "en");
    menu::change(state().as_mut().unwrap(), language, english);
    // The trainer's rows are the trainer's.
    let trainer = crate::trainer::action_index("invincible_vehicle").unwrap();
    assert!(base::ready::not_ready(state().as_ref().unwrap(), look::Item::Trainer(trainer)).is_none());
    trainer::set(&file, trainer, true);
    assert!(crate::trainer::is_on(trainer));
    trainer::set(&file, trainer, false);

    assert!(!press(TOGGLE) && !menu_open() && overlay::painted((output[0], output[1])).is_none());
    // (That the menu is closed is known to the window too.)
    key(0x21, false);
    assert!(!crate::panels::open());
    // (Where they are asked for, pictures of all it can look like: opened once more for them.)
    if let Some(to) = std::env::var_os("SUSPECT_NATIVE_TEST_MENU_SHOTS") {
        press(TOGGLE);
        shots(Path::new(&to), &mut panels);
        for _ in 0..4 {
            if menu_open() {
                press(TOGGLE);
            }
        }
        // (The window's mark of an open menu goes at the next step, as above: left on, it would fail the tests after this one.)
        panels.turn(Some(crate::panels::Event::Key { vk: 0x21, down: false }), std::time::Instant::now());
        assert!(!menu_open() && !crate::panels::open());
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_small_card_starts_as_the_smaller_console_unless_the_player_chose() {
    let of = |kept: Option<&str>, mib: u64| console_of(kept.map(str::to_owned), mib << 20);
    // (8 GB as Windows says it, a little less, and 6.)
    for small in [8192, 7957, 6144] {
        assert_eq!(of(None, small).as_deref(), Some("series-s"));
        assert_eq!(of(Some("series-x"), small).as_deref(), Some("series-x"));
    }
    assert_eq!(of(None, 10240), None);
    assert_eq!(of(None, 0), None);
    assert_eq!(of(Some("series-s"), 24576).as_deref(), Some("series-s"));
}
