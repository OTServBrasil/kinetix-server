// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! What only OTClient understands: a text under a number, for windows that
//! the official client does not have. It is never sent to who did not ask for
//! it, as another client would take the message for something else.

use crate::{
    guilds::{GUILDS, GuildRequest},
    instances::{INSTANCES, InstanceRequest},
    passes::{PASSES, PassRequest},
    sales::{SALES, SaleRequest},
    wire::{Reader, WireError, Writer},
};

/// The number under which a client says what it is, and hears that the others
/// can be used.
const HELLO: u8 = 0;
/// What the clients that understand these messages say they are: ours, and the
/// OTClient that came before it.
const NAMES: [&str; 2] = ["Kinetix", "OTCR"];
/// What charms, imbuements and tiers did.
const POWERS: u8 = 231;
/// What favors the player.
const BONUSES: u8 = 232;

/// What OTClient asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtendedRequest {
    /// That it understands these messages.
    Hello,
    Bonuses,
    /// Apart, as it is far larger than all others.
    Guild(Box<GuildRequest>),
    Sale(Box<SaleRequest>),
    Instance(InstanceRequest),
    Pass(PassRequest),
    /// Something the server does nothing about, such as its language.
    Unknown(u8),
}

impl ExtendedRequest {
    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, WireError> {
        let number = reader.u8()?;
        let text = reader.text()?;
        Ok(match number {
            HELLO if NAMES.contains(&&*text) => Self::Hello,
            BONUSES => Self::Bonuses,
            GUILDS => match GuildRequest::read(&text) {
                Some(request) => Self::Guild(Box::new(request)),
                None => Self::Unknown(number),
            },
            SALES => match SaleRequest::read(&text) {
                Some(request) => Self::Sale(Box::new(request)),
                None => Self::Unknown(number),
            },
            INSTANCES => match InstanceRequest::read(&text) {
                Some(request) => Self::Instance(request),
                None => Self::Unknown(number),
            },
            PASSES => match PassRequest::read(&text) {
                Some(request) => Self::Pass(request),
                None => Self::Unknown(number),
            },
            _ => Self::Unknown(number),
        })
    }
}

/// One line of what the powers of a player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerLine<'a> {
    pub kind: PowerKind,
    pub name: &'a str,
    pub times: u32,
    pub amount: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    Charm,
    Imbuement,
    Tier,
}

/// One line of what favors a player, in seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BonusLine<'a> {
    pub kind: BonusLineKind,
    pub name: &'a str,
    /// Zero for none.
    pub item: u16,
    pub left: u32,
    pub whole: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusLineKind {
    Event,
    Potion,
    PotionWait,
    FoodWait,
}

pub(crate) fn extended(writer: &mut Writer, number: u8, text: &str) {
    writer.u8(0x32).u8(number).text(text);
}

/// Tells OTClient that it may use these messages.
pub fn extended_allowed(writer: &mut Writer) {
    extended(writer, HELLO, "");
}

/// A name with nothing in it that separates fields or lines.
fn plain(name: &str) -> String {
    name.replace(char::is_control, " ")
}

/// What is new since the last time: the client adds it up.
pub fn powers_used<'a>(writer: &mut Writer, lines: impl IntoIterator<Item = PowerLine<'a>>) {
    let lines = lines.into_iter().map(|line| {
        let kind = match line.kind {
            PowerKind::Charm => 'C',
            PowerKind::Imbuement => 'I',
            PowerKind::Tier => 'U',
        };
        let (name, times, amount) = (plain(line.name), line.times, line.amount);
        format!("{kind}\t{name}\t{times}\t{amount}")
    });
    let lines: Vec<_> = lines.collect();
    extended(writer, POWERS, &lines.join("\n"));
}

/// All that favors the player, in the place of what was told before.
pub fn bonuses<'a>(writer: &mut Writer, lines: impl IntoIterator<Item = BonusLine<'a>>) {
    let lines = lines.into_iter().map(|line| {
        let kind = match line.kind {
            BonusLineKind::Event => 'E',
            BonusLineKind::Potion => 'P',
            BonusLineKind::PotionWait => 'C',
            BonusLineKind::FoodWait => 'F',
        };
        let (name, item, left, whole) = (plain(line.name), line.item, line.left, line.whole);
        // The last one says that the time goes by without the player hunting.
        format!("{kind}\t{name}\t{item}\t{left}\t{whole}\t1")
    });
    let lines: Vec<_> = lines.collect();
    extended(writer, BONUSES, &lines.join("\n"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientMessage;

    fn asked(bytes: &[u8]) -> Result<ClientMessage, WireError> {
        ClientMessage::parse(bytes)
    }

    fn written(write: impl FnOnce(&mut Writer)) -> Vec<u8> {
        let mut writer = Writer::default();
        write(&mut writer);
        writer.into_bytes()
    }

    #[test]
    fn a_client_says_what_it_is_and_asks() {
        use ExtendedRequest::{Bonuses, Hello, Unknown};
        let told = |request| Ok(ClientMessage::Extended(request));
        assert_eq!(asked(b"\x32\x00\x04\x00OTCR"), told(Hello));
        assert_eq!(asked(b"\x32\x00\x07\x00Kinetix"), told(Hello));
        assert_eq!(asked(b"\x32\x00\x02\x00v8"), told(Unknown(0)));
        assert_eq!(asked(&[0x32, 232, 0, 0]), told(Bonuses));
        assert_eq!(asked(b"\x32\x01\x02\x00pt"), told(Unknown(1)));
        for cut in [&b"\x32"[..], b"\x32\x00", b"\x32\x00\x04\x00OTC"] {
            assert_eq!(asked(cut), Err(WireError::Truncated));
        }
    }

    #[test]
    fn lines_have_the_fields_the_client_reads() {
        assert_eq!(written(extended_allowed), [0x32, 0, 0, 0]);
        let line = |kind, name, times, amount| PowerLine {
            kind,
            name,
            times,
            amount,
        };
        let lines = [
            line(PowerKind::Charm, "Low\nBlow", 2, 0),
            line(PowerKind::Imbuement, "Void", 1, 35),
            line(PowerKind::Tier, "Ruse", 1, 0),
        ];
        let text = b"C\tLow Blow\t2\t0\nI\tVoid\t1\t35\nU\tRuse\t1\t0";
        let length = u8::try_from(text.len()).unwrap();
        assert_eq!(
            written(|writer| powers_used(writer, lines)),
            [&[0x32, 231, length, 0], &text[..]].concat()
        );
        let line = |kind, item| BonusLine {
            kind,
            name: "x",
            item,
            left: 5,
            whole: 60,
        };
        let lines = [
            line(BonusLineKind::Event, 0),
            line(BonusLineKind::Potion, 1),
            line(BonusLineKind::PotionWait, 2),
            line(BonusLineKind::FoodWait, 3),
        ];
        let text = b"E\tx\t0\t5\t60\t1\nP\tx\t1\t5\t60\t1\nC\tx\t2\t5\t60\t1\nF\tx\t3\t5\t60\t1";
        let length = u8::try_from(text.len()).unwrap();
        assert_eq!(
            written(|writer| bonuses(writer, lines)),
            [&[0x32, 232, length, 0], &text[..]].concat()
        );
        assert_eq!(written(|writer| bonuses(writer, [])), [0x32, 232, 0, 0]);
    }
}
