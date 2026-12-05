//! The .SET rule vocabulary: each IF, AND and THEN type's name, template and operands (set-events.md § 1-3).

/// Which bytes of a clause record an operand reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A single signed or unsigned byte.
    Byte,
    /// A little-endian word.
    Word,
    /// The low byte of a word.
    LowByte,
    /// The high byte of a word.
    HighByte,
    /// A little-endian 32-bit value.
    Dword,
}

impl Part {
    /// The `snake_case` key the JSON uses.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Byte => "byte",
            Self::Word => "word",
            Self::LowByte => "low_byte",
            Self::HighByte => "high_byte",
            Self::Dword => "dword",
        }
    }
}

/// How an operand's value is shown and edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandKind {
    /// An object slot tested by an IF.
    ObjectIf,
    /// An object slot named by a THEN.
    ObjectThen,
    /// A count of 50 Hz ticks.
    Ticks,
    /// A weapon count.
    Count,
    /// An event number.
    Event,
    /// A flag number.
    Flag,
    /// A flag value.
    FlagValue,
    /// A speed in mph.
    Mph,
    /// An amount of money.
    Money,
    /// A percentage.
    Percent,
    /// Minutes after midnight.
    TimeOfDay,
    /// A finish result.
    Finish,
    /// A sound number.
    Sound,
    /// Packed loop, channel and volume bits.
    SoundFlags,
    /// Packed pilot-only and tape-only bits.
    SoundOutput,
    /// A `change` property code.
    ChangeProperty,
    /// A `change` value.
    ChangeValue,
}

impl OperandKind {
    /// The `snake_case` key the JSON uses.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::ObjectIf => "object_if",
            Self::ObjectThen => "object_then",
            Self::Ticks => "ticks",
            Self::Count => "count",
            Self::Event => "event",
            Self::Flag => "flag",
            Self::FlagValue => "flag_value",
            Self::Mph => "mph",
            Self::Money => "money",
            Self::Percent => "percent",
            Self::TimeOfDay => "time_of_day",
            Self::Finish => "finish",
            Self::Sound => "sound",
            Self::SoundFlags => "sound_flags",
            Self::SoundOutput => "sound_output",
            Self::ChangeProperty => "change_property",
            Self::ChangeValue => "change_value",
        }
    }
}

/// One operand of a clause, and where and how it is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operand {
    /// The operand's label in the clause template.
    pub name: &'static str,
    /// The JSON record field that holds its bytes.
    pub field: &'static str,
    /// Which part of that field it uses.
    pub part: Part,
    /// How it is shown and edited.
    pub kind: OperandKind,
}

/// One IF, AND or THEN type and its printf template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clause {
    /// The record's type byte.
    pub code: u8,
    /// The operator's menu name.
    pub name: &'static str,
    /// The TYPESET template, with one backslash before each operand letter.
    pub template: &'static str,
    /// The operands the template reads.
    pub operands: &'static [Operand],
}

/// How a `change` property's value is scaled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    /// A shape number.
    Shape,
    /// A WE position in editor units.
    PositionWe,
    /// An altitude in editor units.
    Altitude,
    /// An SN position in editor units.
    PositionSn,
    /// A roll or heading-pitch angle.
    Angle,
    /// A pitch angle.
    AnglePitch,
    /// A yaw or heading-yaw angle, negated.
    AngleNegated,
    /// An animation rate.
    Anim,
    /// A negated animation rate.
    AnimNegated,
    /// A speed in mph.
    Mph,
    /// An acceleration.
    Acceleration,
    /// A zoom factor.
    Zoom,
    /// An object number.
    Object,
    /// A mover method.
    Method,
    /// A switch.
    Switch,
    /// A distance.
    Distance,
}

impl Scale {
    /// The `snake_case` key the JSON uses.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::PositionWe => "position_we",
            Self::Altitude => "altitude",
            Self::PositionSn => "position_sn",
            Self::Angle => "angle",
            Self::AnglePitch => "angle_pitch",
            Self::AngleNegated => "angle_negated",
            Self::Anim => "anim",
            Self::AnimNegated => "anim_negated",
            Self::Mph => "mph",
            Self::Acceleration => "acceleration",
            Self::Zoom => "zoom",
            Self::Object => "object",
            Self::Method => "method",
            Self::Switch => "switch",
            Self::Distance => "distance",
        }
    }
}

/// One `change` property and its scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeProperty {
    /// The property code in a THEN slot's `secondary_operand`.
    pub code: u8,
    /// The property's menu name.
    pub name: &'static str,
    /// How the slot's 32-bit value is scaled.
    pub scale: Scale,
}

/// The IF types the editor offers, codes 0-4.
pub const IF_TYPES: &[Clause] = &[
    Clause {
        code: 0,
        name: "never",
        template: "never",
        operands: &[],
    },
    Clause {
        code: 1,
        name: "hits",
        template: r"\1O hits \2O",
        operands: &[
            Operand {
                name: "object",
                field: "if_object_1",
                part: Part::Byte,
                kind: OperandKind::ObjectIf,
            },
            Operand {
                name: "hit object",
                field: "if_object_2",
                part: Part::Byte,
                kind: OperandKind::ObjectIf,
            },
        ],
    },
    Clause {
        code: 2,
        name: "crashes",
        template: r"\1O crashes",
        operands: &[Operand {
            name: "object",
            field: "if_object_1",
            part: Part::Byte,
            kind: OperandKind::ObjectIf,
        }],
    },
    Clause {
        code: 3,
        name: "seconds elapsed",
        template: r"\1p seconds have elapsed",
        operands: &[Operand {
            name: "time",
            field: "if_operand",
            part: Part::Word,
            kind: OperandKind::Ticks,
        }],
    },
    Clause {
        code: 4,
        name: "weapon count",
        template: r"weapon count = \1w",
        operands: &[Operand {
            name: "count",
            field: "if_operand",
            part: Part::Word,
            kind: OperandKind::Count,
        }],
    },
];

/// The AND types the editor offers, codes 0-8.
pub const AND_TYPES: &[Clause] = &[
    Clause {
        code: 0,
        name: "nothing",
        template: "",
        operands: &[],
    },
    Clause {
        code: 1,
        name: "before",
        template: r"it's before \1p seconds",
        operands: &[Operand {
            name: "time",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Ticks,
        }],
    },
    Clause {
        code: 2,
        name: "after",
        template: r"it's after \1p seconds",
        operands: &[Operand {
            name: "time",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Ticks,
        }],
    },
    Clause {
        code: 3,
        name: "event happened",
        template: r"event #\1w has happened",
        operands: &[Operand {
            name: "event",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Event,
        }],
    },
    Clause {
        code: 4,
        name: "event not happened",
        template: r"event #\1w hasnt happened",
        operands: &[Operand {
            name: "event",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Event,
        }],
    },
    Clause {
        code: 5,
        name: "flag equals",
        template: r"flag #\1b = \2b",
        operands: &[
            Operand {
                name: "flag",
                field: "operand",
                part: Part::LowByte,
                kind: OperandKind::Flag,
            },
            Operand {
                name: "value",
                field: "operand",
                part: Part::HighByte,
                kind: OperandKind::FlagValue,
            },
        ],
    },
    Clause {
        code: 6,
        name: "flag differs",
        template: r"flag #\1b <> \2b",
        operands: &[
            Operand {
                name: "flag",
                field: "operand",
                part: Part::LowByte,
                kind: OperandKind::Flag,
            },
            Operand {
                name: "value",
                field: "operand",
                part: Part::HighByte,
                kind: OperandKind::FlagValue,
            },
        ],
    },
    Clause {
        code: 7,
        name: "speed below",
        template: r"plane's speed < \1m mph",
        operands: &[Operand {
            name: "speed",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Mph,
        }],
    },
    Clause {
        code: 8,
        name: "speed above",
        template: r"plane's speed > \1m mph",
        operands: &[Operand {
            name: "speed",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Mph,
        }],
    },
];

/// The THEN types the editor offers, codes 0-16.
pub const THEN_TYPES: &[Clause] = &[
    Clause {
        code: 0,
        name: "do nothing",
        template: "do nothing",
        operands: &[],
    },
    Clause {
        code: 1,
        name: "award",
        template: r"award $\3w",
        operands: &[Operand {
            name: "amount",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Money,
        }],
    },
    Clause {
        code: 2,
        name: "play",
        template: r"play \s",
        operands: &[
            Operand {
                name: "sound",
                field: "operand",
                part: Part::Word,
                kind: OperandKind::Sound,
            },
            Operand {
                name: "flags",
                field: "sound_flags",
                part: Part::Byte,
                kind: OperandKind::SoundFlags,
            },
            Operand {
                name: "output",
                field: "sound_output",
                part: Part::Byte,
                kind: OperandKind::SoundOutput,
            },
        ],
    },
    Clause {
        code: 3,
        name: "cut to",
        template: r"cut to \1o",
        operands: &[Operand {
            name: "camera",
            field: "target",
            part: Part::Byte,
            kind: OperandKind::ObjectThen,
        }],
    },
    Clause {
        code: 4,
        name: "set time",
        template: r"set time to \3t",
        operands: &[Operand {
            name: "time",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::TimeOfDay,
        }],
    },
    Clause {
        code: 5,
        name: "finish",
        template: r"finish - \r",
        operands: &[Operand {
            name: "result",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Finish,
        }],
    },
    Clause {
        code: 6,
        name: "change",
        template: r"change \1o's \2v to \x",
        operands: &[
            Operand {
                name: "object",
                field: "target",
                part: Part::Byte,
                kind: OperandKind::ObjectThen,
            },
            Operand {
                name: "property",
                field: "secondary_operand",
                part: Part::Byte,
                kind: OperandKind::ChangeProperty,
            },
            Operand {
                name: "value",
                field: "operand",
                part: Part::Dword,
                kind: OperandKind::ChangeValue,
            },
        ],
    },
    Clause {
        code: 7,
        name: "wait",
        template: r"wait \3p seconds",
        operands: &[Operand {
            name: "time",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Ticks,
        }],
    },
    Clause {
        code: 8,
        name: "start recording",
        template: "start recording",
        operands: &[],
    },
    Clause {
        code: 9,
        name: "stop recording",
        template: "stop recording",
        operands: &[],
    },
    Clause {
        code: 10,
        name: "stop",
        template: r"stop \1o",
        operands: &[Operand {
            name: "object",
            field: "target",
            part: Part::Byte,
            kind: OperandKind::ObjectThen,
        }],
    },
    Clause {
        code: 11,
        name: "kill",
        template: r"kill \1o",
        operands: &[Operand {
            name: "object",
            field: "target",
            part: Part::Byte,
            kind: OperandKind::ObjectThen,
        }],
    },
    Clause {
        code: 12,
        name: "explode",
        template: r"explode \1o",
        operands: &[Operand {
            name: "object",
            field: "target",
            part: Part::Byte,
            kind: OperandKind::ObjectThen,
        }],
    },
    Clause {
        code: 13,
        name: "fade",
        template: r"fade to \3w%",
        operands: &[Operand {
            name: "percent",
            field: "operand",
            part: Part::Word,
            kind: OperandKind::Percent,
        }],
    },
    Clause {
        code: 14,
        name: "set flag",
        template: r"set flag #\2b to \3b",
        operands: &[
            Operand {
                name: "flag",
                field: "secondary_operand",
                part: Part::Byte,
                kind: OperandKind::Flag,
            },
            Operand {
                name: "value",
                field: "operand",
                part: Part::LowByte,
                kind: OperandKind::FlagValue,
            },
        ],
    },
    Clause {
        code: 15,
        name: "modify flag",
        template: r"modify flag #\2b by \3b",
        operands: &[
            Operand {
                name: "flag",
                field: "secondary_operand",
                part: Part::Byte,
                kind: OperandKind::Flag,
            },
            Operand {
                name: "value",
                field: "operand",
                part: Part::LowByte,
                kind: OperandKind::FlagValue,
            },
        ],
    },
    Clause {
        code: 16,
        name: "stop recording if autoediting",
        template: "stop recording if autoediting",
        operands: &[],
    },
];

/// The finish result names, codes 0-12.
pub const FINISH_RESULTS: &[&str] = &[
    "success",
    "general failure",
    "too high",
    "too low",
    "off to the right",
    "off to the left",
    "too far away",
    "too close",
    "too early",
    "too late",
    "missed mark",
    "hospital",
    "crash OK",
];

/// The `change` properties, codes 0-23.
pub const CHANGE_PROPERTIES: &[ChangeProperty] = &[
    ChangeProperty {
        code: 0,
        name: "shape",
        scale: Scale::Shape,
    },
    ChangeProperty {
        code: 1,
        name: "WE position",
        scale: Scale::PositionWe,
    },
    ChangeProperty {
        code: 2,
        name: "altitude",
        scale: Scale::Altitude,
    },
    ChangeProperty {
        code: 3,
        name: "SN position",
        scale: Scale::PositionSn,
    },
    ChangeProperty {
        code: 4,
        name: "roll",
        scale: Scale::Angle,
    },
    ChangeProperty {
        code: 5,
        name: "pitch",
        scale: Scale::AnglePitch,
    },
    ChangeProperty {
        code: 6,
        name: "yaw",
        scale: Scale::AngleNegated,
    },
    ChangeProperty {
        code: 7,
        name: "roll anim",
        scale: Scale::Anim,
    },
    ChangeProperty {
        code: 8,
        name: "pitch anim",
        scale: Scale::Anim,
    },
    ChangeProperty {
        code: 9,
        name: "yaw anim",
        scale: Scale::AnimNegated,
    },
    ChangeProperty {
        code: 10,
        name: "heading pitch",
        scale: Scale::Angle,
    },
    ChangeProperty {
        code: 11,
        name: "heading yaw",
        scale: Scale::AngleNegated,
    },
    ChangeProperty {
        code: 12,
        name: "heading pitch anim",
        scale: Scale::Anim,
    },
    ChangeProperty {
        code: 13,
        name: "heading yaw anim",
        scale: Scale::AnimNegated,
    },
    ChangeProperty {
        code: 14,
        name: "speed",
        scale: Scale::Mph,
    },
    ChangeProperty {
        code: 15,
        name: "acceleration",
        scale: Scale::Acceleration,
    },
    ChangeProperty {
        code: 16,
        name: "zoom",
        scale: Scale::Zoom,
    },
    ChangeProperty {
        code: 17,
        name: "watch obj",
        scale: Scale::Object,
    },
    ChangeProperty {
        code: 18,
        name: "method",
        scale: Scale::Method,
    },
    ChangeProperty {
        code: 19,
        name: "method obj",
        scale: Scale::Object,
    },
    ChangeProperty {
        code: 20,
        name: "visibility",
        scale: Scale::Switch,
    },
    ChangeProperty {
        code: 21,
        name: "collideability",
        scale: Scale::Switch,
    },
    ChangeProperty {
        code: 22,
        name: "auto zoom",
        scale: Scale::Switch,
    },
    ChangeProperty {
        code: 23,
        name: "distance",
        scale: Scale::Distance,
    },
];

/// The mover methods the per-tick handler implements, codes 0-5.
pub const METHODS: &[&str] = &["Face", "Free", "Seek", "Spot", "Follow", "Attach"];

/// Returns the IF type with `code`, if the table has one.
#[must_use]
pub fn if_type(code: u8) -> Option<&'static Clause> {
    IF_TYPES.iter().find(|clause| clause.code == code)
}

/// Returns the AND type with `code`, if the table has one.
#[must_use]
pub fn and_type(code: u8) -> Option<&'static Clause> {
    AND_TYPES.iter().find(|clause| clause.code == code)
}

/// Returns the THEN type with `code`, if the table has one.
#[must_use]
pub fn then_type(code: u8) -> Option<&'static Clause> {
    THEN_TYPES.iter().find(|clause| clause.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts a clause table's codes are contiguous from 0.
    fn assert_codes(clauses: &[Clause]) {
        for (index, clause) in clauses.iter().enumerate() {
            assert_eq!(usize::from(clause.code), index, "codes ascend from 0");
        }
    }

    /// Asserts a change-property table's codes are contiguous from 0.
    fn assert_property_codes(properties: &[ChangeProperty]) {
        for (index, property) in properties.iter().enumerate() {
            assert_eq!(usize::from(property.code), index, "codes ascend from 0");
        }
    }

    /// True when every operand reads one of `fields`.
    fn fields_are_valid(clause: &Clause, fields: &[&str]) -> bool {
        clause
            .operands
            .iter()
            .all(|operand| fields.contains(&operand.field))
    }

    #[test]
    fn each_table_starts_at_zero_and_has_no_gaps() {
        assert_codes(IF_TYPES);
        assert_codes(AND_TYPES);
        assert_codes(THEN_TYPES);
        assert_property_codes(CHANGE_PROPERTIES);
    }

    #[test]
    fn each_table_has_the_documented_size() {
        assert_eq!(IF_TYPES.len(), 5);
        assert_eq!(AND_TYPES.len(), 9);
        assert_eq!(THEN_TYPES.len(), 17);
        assert_eq!(CHANGE_PROPERTIES.len(), 24);
        assert_eq!(FINISH_RESULTS.len(), 13);
        assert_eq!(METHODS.len(), 6);
    }

    #[test]
    fn every_operand_reads_a_field_of_its_clause() {
        let if_fields = ["if_object_1", "if_object_2", "if_operand"];
        let and_fields = ["operand"];
        let then_fields = [
            "target",
            "secondary_operand",
            "operand",
            "sound_flags",
            "sound_output",
        ];
        assert!(
            IF_TYPES
                .iter()
                .all(|clause| fields_are_valid(clause, &if_fields)),
            "an IF operand names an IF field"
        );
        assert!(
            AND_TYPES
                .iter()
                .all(|clause| fields_are_valid(clause, &and_fields)),
            "an AND operand names the operand field"
        );
        assert!(
            THEN_TYPES
                .iter()
                .all(|clause| fields_are_valid(clause, &then_fields)),
            "a THEN operand names a THEN field"
        );
    }

    #[test]
    fn the_lookups_find_the_table_entry_and_none_past_it() {
        assert_eq!(if_type(1).map(|clause| clause.name), Some("hits"));
        assert_eq!(and_type(8).map(|clause| clause.name), Some("speed above"));
        assert_eq!(
            then_type(16).map(|clause| clause.name),
            Some("stop recording if autoediting")
        );
        assert!(if_type(5).is_none(), "past the IF table");
        assert!(and_type(9).is_none(), "past the AND table");
        assert!(then_type(17).is_none(), "past the THEN table");
    }

    #[test]
    fn the_keys_are_the_documented_snake_case_names() {
        assert_eq!(Part::LowByte.key(), "low_byte");
        assert_eq!(Part::Dword.key(), "dword");
        assert_eq!(OperandKind::TimeOfDay.key(), "time_of_day");
        assert_eq!(OperandKind::ChangeValue.key(), "change_value");
        assert_eq!(Scale::PositionWe.key(), "position_we");
        assert_eq!(Scale::AngleNegated.key(), "angle_negated");
    }

    /// The IF or THEN clause byte an operand starts at.
    fn offset(operand: &Operand) -> usize {
        match (operand.field, operand.part) {
            ("if_object_2" | "secondary_operand", _) => 2,
            ("operand", Part::HighByte) => 4,
            ("operand", _) => 3,
            ("sound_flags", _) => 5,
            ("sound_output", _) => 6,
            _ => 1,
        }
    }

    /// The `\N` offsets a template prints.
    fn template_offsets(template: &str) -> Vec<usize> {
        let mut out: Vec<usize> = template
            .split('\\')
            .skip(1)
            .filter_map(|rest| rest.chars().next()?.to_digit(10))
            .filter_map(|digit| usize::try_from(digit).ok())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Checks each template offset against the operands' implied offsets.
    fn templates_match(clauses: &[Clause], and_clause: bool) {
        for clause in clauses {
            let mut printed: Vec<usize> = clause
                .operands
                .iter()
                .filter(|operand| {
                    !matches!(
                        operand.kind,
                        OperandKind::Sound
                            | OperandKind::SoundFlags
                            | OperandKind::SoundOutput
                            | OperandKind::Finish
                            | OperandKind::ChangeValue
                    )
                })
                .map(|operand| {
                    if and_clause {
                        if operand.part == Part::HighByte { 2 } else { 1 }
                    } else {
                        offset(operand)
                    }
                })
                .collect();
            printed.sort_unstable();
            printed.dedup();
            assert_eq!(
                template_offsets(clause.template),
                printed,
                "{} template offsets",
                clause.name
            );
        }
    }

    #[test]
    fn each_template_offset_is_an_operand_offset() {
        templates_match(IF_TYPES, false);
        templates_match(AND_TYPES, true);
        templates_match(THEN_TYPES, false);
    }
}
