//! The panels over the lab: time (pause, speed, a new lab), the settings, and the inspector that
//! lists the instructions on the strand of the life form picked.

use crate::lab::{Blocks, Lab, SPEEDS};
use crate::lang::{self, t};
use crate::view::atom_color;
use crate::zoom::{self, Zoom};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use technogenesis_sim::{
    ATOMS_PER_INSTRUCTION, Atom, Fate, Knob, LifeForm, MAX_ENERGY, MAX_INSTRUCTIONS, SIDES,
};

const PANEL: Color = Color::srgba(0.025, 0.055, 0.075, 0.86);
const PANEL_BORDER: Color = Color::srgba(0.35, 0.6, 0.7, 0.3);
const BUTTON: Color = Color::srgba(0.1, 0.19, 0.24, 0.95);
const TEXT: Color = Color::srgb(0.87, 0.94, 0.96);
const MUTED: Color = Color::srgb(0.56, 0.68, 0.72);
const ACCENT: Color = Color::srgb(0.55, 0.9, 0.85);
/// Narrower than this, the settings start folded away.
const NARROW: f32 = 900.0;
/// Instructions in one column of the inspector.
const COLUMN: usize = MAX_INSTRUCTIONS / 2;
const HOLE: Color = Color::srgba(1.0, 0.45, 0.4, 0.18);

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        let font = {
            let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
            fonts.add(Font::from_bytes(
                include_bytes!("../assets/fonts/Saira.ttf").to_vec(),
            ))
        };
        app.insert_resource(Fonts(font))
            .insert_resource(ShowSettings(true))
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (
                    refresh_texts,
                    refresh_atoms,
                    refresh_rows,
                    show_panels,
                    fold_on_narrow_screens,
                ),
            );
    }
}

#[derive(Resource)]
struct Fonts(Handle<Font>);

impl Fonts {
    fn text(&self, size: f32) -> TextFont {
        TextFont {
            font: self.0.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }
}

#[derive(Resource)]
struct ShowSettings(bool);

/// A text that follows the lab.
#[derive(Component, Clone, Copy)]
enum Live {
    Pause,
    Speed,
    Stats,
    Knob(Knob),
    Title,
    Info,
    Strand,
    Instruction(usize),
    AtomLetter(usize),
}

#[derive(Component)]
struct SettingsPanel;

#[derive(Component)]
struct Inspector;

/// The list of instructions, folded away on a small screen while one looks at the strand itself.
#[derive(Component)]
struct Code;

/// The line of the instruction at this place on the strand.
#[derive(Component)]
struct Row(usize);

/// The square of the atom at this place on the strand.
#[derive(Component)]
struct AtomCell(usize);

fn panel_node(node: Node) -> (Node, BackgroundColor, BorderColor, Blocks) {
    (
        Node {
            padding: UiRect::all(px(10)),
            border: px(1).all(),
            border_radius: BorderRadius::all(px(10)),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(PANEL_BORDER),
        Blocks,
    )
}

fn button(fonts: &Fonts, label: &str) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(10), px(4)),
            min_width: px(32),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        Button,
        BackgroundColor(BUTTON),
        children![(Text::new(label), fonts.text(15.0), TextColor(TEXT))],
    )
}

fn live_text(fonts: &Fonts, live: Live, size: f32, color: Color) -> impl Bundle {
    (live, Text::new(""), fonts.text(size), TextColor(color))
}

fn spawn(mut commands: Commands, fonts: Res<Fonts>) {
    let fonts = &*fonts;

    // Time, centered at the top. The row spanning the width lets clicks through; only the bar
    // itself blocks them.
    let bar = commands
        .spawn(panel_node(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(8), px(6)),
            ..default()
        }))
        .id();
    let pause = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(4)),
                min_width: px(78),
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            Button,
            BackgroundColor(BUTTON),
            children![live_text(fonts, Live::Pause, 15.0, TEXT)],
        ))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.paused = !lab.paused)
        .id();
    let slower = commands
        .spawn(button(fonts, "−"))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.slower())
        .id();
    let speed = commands
        .spawn((
            Node {
                min_width: px(44),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![live_text(fonts, Live::Speed, 16.0, ACCENT)],
        ))
        .id();
    let faster = commands
        .spawn(button(fonts, "+"))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.faster())
        .id();
    let renew = commands
        .spawn(button(fonts, t("New lab", "Nouveau labo")))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.renew())
        .id();
    let settings = commands
        .spawn(button(fonts, t("Settings", "Réglages")))
        .observe(|_: On<Activate>, mut show: ResMut<ShowSettings>| show.0 = !show.0)
        .id();
    commands
        .entity(bar)
        .add_children(&[pause, slower, speed, faster, renew, settings]);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(8),
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .add_child(bar);

    // What the lab has become, at the bottom.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(6),
            left: px(0),
            right: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            live_text(fonts, Live::Stats, 14.0, TEXT),
            (
                Text::new(
                    t(
                        "Space: pause · + / −: speed · N: new lab · click: inspect a form · wheel: zoom · drag: move · Z: its strand",
                        "Espace : pause · + / − : vitesse · N : nouveau labo · clic : inspecter une forme · molette : zoom · glisser : déplacer · Z : son brin",
                    )
                ),
                fonts.text(12.0),
                TextColor(MUTED),
            ),
        ],
    ));

    spawn_settings(&mut commands, fonts);
    spawn_inspector(&mut commands, fonts);
}

fn spawn_settings(commands: &mut Commands, fonts: &Fonts) {
    let panel = commands
        .spawn((
            SettingsPanel,
            panel_node(Node {
                position_type: PositionType::Absolute,
                top: px(64),
                left: px(10),
                width: px(330),
                flex_direction: FlexDirection::Column,
                row_gap: px(0),
                ..default()
            }),
        ))
        .with_child((
            Text::new(t("Lab settings", "Réglages du labo")),
            fonts.text(17.0),
            TextColor(ACCENT),
        ))
        .id();
    for knob in Knob::ALL {
        let label = if knob.on_next_lab() {
            format!("{} *", t(knob.label_en(), knob.label()))
        } else {
            t(knob.label_en(), knob.label()).to_string()
        };
        let down = commands
            .spawn(button(fonts, "−"))
            .observe(move |_: On<Activate>, mut lab: ResMut<Lab>| {
                knob.nudge(&mut lab.params, -1);
                lab.apply_params();
            })
            .id();
        let up = commands
            .spawn(button(fonts, "+"))
            .observe(move |_: On<Activate>, mut lab: ResMut<Lab>| {
                knob.nudge(&mut lab.params, 1);
                lab.apply_params();
            })
            .id();
        let name = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![(Text::new(label), fonts.text(14.0), TextColor(TEXT))],
            ))
            .id();
        let value = commands
            .spawn((
                Node {
                    width: px(66),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![live_text(fonts, Live::Knob(knob), 14.0, ACCENT)],
            ))
            .id();
        let row = commands
            .spawn(Node {
                height: px(25),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            })
            .add_children(&[name, down, value, up])
            .id();
        commands.entity(panel).add_child(row);
    }
    commands.entity(panel).with_child((
        Text::new(t("* from the next lab", "* au prochain labo")),
        fonts.text(12.0),
        TextColor(MUTED),
    ));
}

fn spawn_inspector(commands: &mut Commands, fonts: &Fonts) {
    let look = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(4)),
                margin: UiRect::vertical(px(4)),
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            Button,
            BackgroundColor(BUTTON),
            children![live_text(fonts, Live::Strand, 14.0, TEXT)],
        ))
        .observe(|_: On<Activate>, lab: Res<Lab>, mut zoom: ResMut<Zoom>| {
            zoom::toggle(&lab, &mut zoom);
        })
        .id();
    let code = commands
        .spawn((
            Code,
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                ..default()
            },
        ))
        .id();
    for column in 0..MAX_INSTRUCTIONS / COLUMN {
        let list = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..default()
            })
            .id();
        for k in 0..COLUMN {
            let row = spawn_row(commands, fonts, column * COLUMN + k);
            commands.entity(list).add_child(row);
        }
        commands.entity(code).add_child(list);
    }
    commands
        .spawn((
            Inspector,
            panel_node(Node {
                position_type: PositionType::Absolute,
                top: px(64),
                right: px(6),
                min_width: px(230),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                display: Display::None,
                ..default()
            }),
            children![
                live_text(fonts, Live::Title, 17.0, ACCENT),
                live_text(fonts, Live::Info, 13.0, TEXT),
            ],
        ))
        .add_children(&[look, code]);
}

/// One instruction: its three atoms, and what it does.
fn spawn_row(commands: &mut Commands, fonts: &Fonts, at: usize) -> Entity {
    commands
        .spawn((
            Row(at),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(2),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|row| {
            for k in 0..ATOMS_PER_INSTRUCTION {
                let site = at * ATOMS_PER_INSTRUCTION + k;
                row.spawn((
                    AtomCell(site),
                    Node {
                        width: px(15),
                        height: px(16),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(HOLE),
                    children![live_text(
                        fonts,
                        Live::AtomLetter(site),
                        11.0,
                        Color::srgb(0.04, 0.06, 0.08)
                    )],
                ));
            }
            row.spawn((
                Node {
                    margin: UiRect::left(px(4)),
                    ..default()
                },
                children![live_text(fonts, Live::Instruction(at), 12.0, TEXT)],
            ));
        })
        .id()
}

fn show_panels(
    lab: Res<Lab>,
    show: Res<ShowSettings>,
    zoom: Res<Zoom>,
    windows: Query<&Window>,
    mut settings: Query<&mut Node, (With<SettingsPanel>, Without<Inspector>, Without<Code>)>,
    mut inspector: Query<&mut Node, (With<Inspector>, Without<SettingsPanel>, Without<Code>)>,
    mut code: Query<&mut Node, (With<Code>, Without<Inspector>, Without<SettingsPanel>)>,
) {
    let display = |on: bool| if on { Display::Flex } else { Display::None };
    for mut node in &mut settings {
        let wanted = display(show.0);
        if node.display != wanted {
            node.display = wanted;
        }
    }
    for mut node in &mut inspector {
        let wanted = display(lab.selected.is_some());
        if node.display != wanted {
            node.display = wanted;
        }
    }
    let narrow = windows.single().is_ok_and(|w| w.width() < NARROW);
    for mut node in &mut code {
        let wanted = display(!(narrow && zoom.is_close()));
        if node.display != wanted {
            node.display = wanted;
        }
    }
}

/// On a phone the settings would cover the lab: folded at first, a press on Réglages opens them.
fn fold_on_narrow_screens(
    windows: Query<&Window>,
    mut show: ResMut<ShowSettings>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    if let Ok(window) = windows.single()
        && window.width() > 0.0
    {
        *done = true;
        if window.width() < NARROW {
            show.0 = false;
        }
    }
}

fn decimal(value: f32, digits: usize) -> String {
    comma(format!("{value:.digits$}"))
}

/// The decimal separator of the language: a comma in French, a point in English.
fn comma(text: String) -> String {
    if lang::french() {
        text.replace('.', ",")
    } else {
        text
    }
}

fn duration(seconds: f64) -> String {
    let s = seconds as u64;
    match (s / 3600, (s / 60) % 60, s % 60) {
        (0, 0, s) => format!("{s} s"),
        (0, m, s) => format!("{m} min {s:02} s"),
        (h, m, _) => format!("{h} h {m:02} min"),
    }
}

fn stats(lab: &Lab) -> String {
    let census = lab.world.census();
    let totals = lab.world.totals();
    let time = duration(lab.world.time());
    let mean = decimal(census.mean_generation, 1);
    let diversity = decimal(census.diversity, 2);
    let length = census.mean_length.round();
    let (divisions, pieces, viruses) = (totals.divisions, census.pieces, census.viruses);
    let (population, max, births, ruptures, crumbled, mutations) = (
        census.population,
        census.max_generation,
        totals.births,
        totals.ruptures,
        totals.crumbled,
        totals.mutations,
    );
    if lang::french() {
        format!(
            "{time} · {population} formes · génération moyenne {mean} (max {max}) · {births} naissances dont {divisions} divisions · {ruptures} ruptures · {crumbled} désagrégées · {mutations} mutations · codes de {length} instructions, diversité {diversity} · {pieces} bouts de code dans l'eau, {viruses} virus"
        )
    } else {
        format!(
            "{time} · {population} forms · mean generation {mean} (max {max}) · {births} births, {divisions} by splitting · {ruptures} ruptures · {crumbled} crumbled · {mutations} mutations · codes of {length} instructions, diversity {diversity} · {pieces} pieces of code in the water, {viruses} viruses"
        )
    }
}

/// What a life form has in stock, and the chains it built, from foot to end.
fn inside(life: &LifeForm) -> String {
    let all: u16 = life.cell.stock.iter().sum();
    let stock: Vec<String> = Atom::ALL
        .iter()
        .zip(life.cell.stock)
        .map(|(atom, n)| format!("{} {n}", atom.letter()))
        .collect();
    let names = [
        t("front", "avant"),
        t("left", "gauche"),
        t("right", "droite"),
        t("back", "arrière"),
    ];
    let chains: Vec<String> = (0..SIDES)
        .filter(|&side| !life.cell.chains[side].atoms.is_empty())
        .map(|side| {
            let atoms = &life.cell.chains[side].atoms;
            let letters: String = atoms.iter().map(|a| a.letter()).collect();
            format!("{} {letters}", names[side])
        })
        .collect();
    let chains = if chains.is_empty() {
        t("none", "aucune").to_string()
    } else {
        chains.join(" · ")
    };
    format!(
        "{} {:.0} % · {} {}/{all}\n{} {}\n{} {chains}",
        t("Energy", "Énergie"),
        life.cell.energy / MAX_ENERGY * 100.0,
        t("charged atoms", "atomes chargés"),
        life.cell.charged,
        t("Stock:", "Stock :"),
        stock.join(" · "),
        t("Chains:", "Chaînes :"),
    )
}

fn info(life: &LifeForm) -> String {
    let french = lang::french();
    let origin = match (life.parents, french) {
        (Some((a, b)), true) if a == b => format!("née de la division de n° {a}"),
        (Some((a, b)), false) if a == b => format!("born of no. {a} splitting"),
        (Some((a, b)), true) => format!("née de n° {a} et n° {b}"),
        (Some((a, b)), false) => format!("born of no. {a} and no. {b}"),
        (None, _) => t("from the original lab", "du labo d'origine").to_string(),
    };
    let state = match life.dying {
        None => t("alive", "vivante"),
        Some(d) if d.fate == Fate::Ruptured => t(
            "membrane ruptured, dissolving",
            "membrane rompue, se dissout",
        ),
        Some(_) => t(
            "too many holes, coming apart",
            "membrane trop trouée, se désagrège",
        ),
    };
    let (generation, age, membrane, mutations) = (
        life.generation,
        duration(f64::from(life.age)),
        (life.health() * 100.0).round(),
        life.mutations,
    );
    let plural = |n: usize| if n > 1 { "s" } else { "" };
    let (length, holes) = (life.dna.instructions(), life.dna.holes());
    let (mutated, holed) = (plural(mutations as usize), plural(holes));
    let mut inside = inside(life);
    if let Some(daughter) = &life.cell.daughter {
        let share = (daughter.share() * 100.0).round();
        inside += &format!(
            "\n{} {share} %",
            t("Copying its strand:", "Copie de son brin :")
        );
    }
    if french {
        format!(
            "Génération {generation}, {origin}\nÂge {age} · membrane {membrane} %\n{length} instructions · {mutations} mutation{mutated} · {holes} trou{holed}\n{inside}\n{state}"
        )
    } else {
        format!(
            "Generation {generation}, {origin}\nAge {age} · membrane {membrane} %\n{length} instructions · {mutations} mutation{mutated} · {holes} hole{holed}\n{inside}\n{state}"
        )
    }
}

fn refresh_texts(lab: Res<Lab>, zoom: Res<Zoom>, mut texts: Query<(&Live, &mut Text)>) {
    let selected = lab.selected.and_then(|id| lab.world.get(id));
    for (live, mut text) in &mut texts {
        let wanted = match *live {
            Live::Pause => if lab.paused {
                t("Play", "Lecture")
            } else {
                "Pause"
            }
            .to_string(),
            Live::Speed => {
                let speed = SPEEDS[lab.speed];
                if speed < 1.0 {
                    format!("×{}", decimal(speed, 2).trim_end_matches('0'))
                } else {
                    format!("×{speed}")
                }
            }
            Live::Stats => stats(&lab),
            Live::Knob(knob) => comma(knob.format(knob.get(&lab.params), lang::french())),
            Live::Title => selected.map_or(String::new(), |l| {
                format!("{} {}", t("Form no.", "Forme n°"), l.id)
            }),
            Live::Info => selected.map_or(String::new(), info),
            Live::Strand => if zoom.is_close() {
                t("Back to the whole lab", "Revenir au labo entier")
            } else {
                t("See its strand", "Voir le brin")
            }
            .to_string(),
            Live::Instruction(at) => {
                selected
                    .filter(|l| at < l.dna.instructions())
                    .map_or(String::new(), |l| match l.dna.read(at) {
                        Some(op) => op.describe(lang::french()),
                        None => t("unreadable", "illisible").to_string(),
                    })
            }
            Live::AtomLetter(at) => selected
                .and_then(|l| l.dna.sites().get(at).copied().flatten())
                .map_or(String::new(), |atom| atom.letter().to_string()),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn refresh_atoms(lab: Res<Lab>, mut cells: Query<(&AtomCell, &mut BackgroundColor)>) {
    let Some(life) = lab.selected.and_then(|id| lab.world.get(id)) else {
        return;
    };
    for (cell, mut background) in &mut cells {
        let site = life.dna.sites().get(cell.0).copied().flatten();
        let wanted = site.map_or(HOLE, atom_color);
        if background.0 != wanted {
            background.0 = wanted;
        }
    }
}

/// As many lines as the strand has instructions.
fn refresh_rows(lab: Res<Lab>, mut rows: Query<(&Row, &mut Node)>) {
    let Some(life) = lab.selected.and_then(|id| lab.world.get(id)) else {
        return;
    };
    for (row, mut node) in &mut rows {
        let wanted = if row.0 < life.dna.instructions() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != wanted {
            node.display = wanted;
        }
    }
}
