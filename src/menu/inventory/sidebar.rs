//! Only the station that was opened owns the recipe pane.
use super::*;
use crate::game::Layer;

impl Style<'_> {
    pub(super) fn sidebar(
        &self,
        p: &mut ChildSpawnerCommands,
        stats: &Stats,
        m: &Menu,
        icons: &Icons,
    ) {
        if let Some(station) = m.station {
            let item = match station {
                Station::Armor => Block::Armorer,
                Station::Tools => Block::ToolBench,
            };
            p.spawn(row()).with_children(|h| {
                self.sprite(h, icons, item, 44.);
                self.text(h, self.locale.text(item.name_key()), 24., GOLD);
            });
            let page = m
                .workshop
                .filter(|page| page.station() == m.station)
                .unwrap_or_else(|| WorkPage::first(m.station));
            self.workshop(p, stats, page, icons);
            return;
        }
        let training = m.training && !stats.creative;
        // Creative characters have a free wardrobe. No station is required there.
        let group = stats.creative.then_some(Station::Armor);
        let page = m.workshop.filter(|p| p.station() == group);
        p.spawn(Node {
            column_gap: px(7),
            ..row()
        })
        .with_children(|q| {
            let width = if stats.creative { 214. } else { 140. };
            self.button(
                q,
                self.locale.text("inventory.armor"),
                Action::Workshop(None),
                page.is_none() && !training,
                width,
            );
            if !stats.creative {
                self.button(
                    q,
                    self.locale.text("rpg.title"),
                    Action::Training,
                    training,
                    width,
                );
            }
            self.button(
                q,
                self.locale.text(if stats.creative {
                    "inventory.wardrobe"
                } else {
                    "inventory.workshop"
                }),
                Action::Workshop(Some(WorkPage::first(group))),
                page.is_some(),
                width,
            );
        });
        if training {
            self.training_panel(p, stats);
        } else if let Some(page) = page {
            self.workshop(p, stats, page, icons);
        } else {
            self.armor(p, stats, m, icons);
        }
    }

    fn armor(&self, p: &mut ChildSpawnerCommands, s: &Stats, m: &Menu, icons: &Icons) {
        let pools = s.pools();
        self.text(
            p,
            format!(
                "{}   ·   {} {}",
                self.locale.text(s.race.name_key()),
                self.locale.text("hud.level"),
                s.level()
            ),
            22.,
            GOLD,
        );
        p.spawn(Node{column_gap:px(21),..row()}).with_children(|q|{
            for (offset,title) in [(0,"gear.cloth"),(4,"gear.outer")] {
                if offset==4 {self.figure(q,156.);}
                q.spawn(column(5.)).with_children(|col|{
                    self.text(col,self.locale.text(title),15.,GOLD);
                    for i in offset..offset+4 {
                        let idx=EQUIP+i;
                        let worn=s.gear.equipped(i);
                        let active=matches!(m.picked,Some(Pick::Source(j,_)) if j==idx || (j<SLOTS && s.at(j).and_then(Block::garment).is_some_and(|(l,k)|l.slot(k)==i)));
                        col.spawn((Button,Action::Belt(idx),Accent(active),cell(active,54.,54.))).with_children(|slot|{
                            let b=worn.unwrap_or_else(|| if offset==0 {Layer::Cloth.item(i)}else{Layer::Iron.item(i-4)});
                            let mut icon=ImageNode::new(icons.item(b,false));
                            if worn.is_none(){icon.color=Color::srgba(0.75,0.86,1.,0.32);}
                            slot.spawn((icon,Node{width:px(42),height:px(42),..default()},FocusPolicy::Pass));
                        });
                    }
                });
            }
        });
        p.spawn((
            Node {
                width: percent(100),
                padding: UiRect::vertical(px(6)),
                ..column(4.)
            },
            BackgroundColor(crate::theme::INSET),
            BorderRadius::all(px(5)),
        ))
        .with_children(|q| {
            self.text(
                q,
                self.locale.format(
                    "inventory.health",
                    &[
                        ("hp", &s.hp),
                        ("max", &pools.hp),
                        ("defense", &s.gear.protection()),
                    ],
                ),
                16.,
                CREAM,
            );
            self.text(
                q,
                format!(
                    "MP  {}/{}    ·    {}",
                    s.mana.0 as u32,
                    pools.mp,
                    if s.spell.unlocked(s) {
                        format!(
                            "{}  ·  {} MP",
                            self.locale.text(s.spell.key()),
                            s.spell.cost()
                        )
                    } else {
                        self.locale.text("magic.none").to_string()
                    }
                ),
                15.,
                Color::srgb_u8(138, 208, 255),
            );
        });
    }
}
