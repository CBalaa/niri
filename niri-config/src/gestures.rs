use knuffel::errors::DecodeError;

use crate::utils::MergeWith;
use crate::{FloatOrInt, Key, Modifiers, Trigger};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Gestures {
    pub dnd_edge_view_scroll: DndEdgeViewScroll,
    pub dnd_edge_workspace_switch: DndEdgeWorkspaceSwitch,
    pub hot_corners: HotCorners,
    pub mouse_navigation: MouseNavigation,
}

#[derive(knuffel::Decode, Debug, Default, Clone, Copy, PartialEq)]
pub struct GesturesPart {
    #[knuffel(child)]
    pub dnd_edge_view_scroll: Option<DndEdgeViewScrollPart>,
    #[knuffel(child)]
    pub dnd_edge_workspace_switch: Option<DndEdgeWorkspaceSwitchPart>,
    #[knuffel(child)]
    pub hot_corners: Option<HotCorners>,
    #[knuffel(child, unwrap(argument))]
    pub mouse_navigation: Option<MouseNavigation>,
}

impl MergeWith<GesturesPart> for Gestures {
    fn merge_with(&mut self, part: &GesturesPart) {
        merge!(
            (self, part),
            dnd_edge_view_scroll,
            dnd_edge_workspace_switch,
        );
        merge_clone!((self, part), hot_corners, mouse_navigation);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseNavigation(pub Key);

impl Default for MouseNavigation {
    fn default() -> Self {
        Self(Key {
            trigger: Trigger::MouseMiddle,
            modifiers: Modifiers::COMPOSITOR,
        })
    }
}

impl<S: knuffel::traits::ErrorSpan> knuffel::DecodeScalar<S> for MouseNavigation {
    fn type_check(
        type_name: &Option<knuffel::span::Spanned<knuffel::ast::TypeName, S>>,
        ctx: &mut knuffel::decode::Context<S>,
    ) {
        if let Some(type_name) = type_name {
            ctx.emit_error(DecodeError::unexpected(
                type_name,
                "type name",
                "no type name expected for this node",
            ));
        }
    }

    fn raw_decode(
        val: &knuffel::span::Spanned<knuffel::ast::Literal, S>,
        ctx: &mut knuffel::decode::Context<S>,
    ) -> Result<Self, DecodeError<S>> {
        let knuffel::ast::Literal::String(value) = &**val else {
            ctx.emit_error(DecodeError::unsupported(
                val,
                "mouse-navigation must be a string",
            ));
            return Ok(Self::default());
        };

        match value.parse::<Key>() {
            Ok(key)
                if matches!(
                    key.trigger,
                    Trigger::MouseLeft
                        | Trigger::MouseRight
                        | Trigger::MouseMiddle
                        | Trigger::MouseBack
                        | Trigger::MouseForward
                ) =>
            {
                Ok(Self(key))
            }
            Ok(_) => {
                ctx.emit_error(DecodeError::unsupported(
                    val,
                    "mouse-navigation must use MouseLeft, MouseRight, MouseMiddle, MouseBack, or MouseForward",
                ));
                Ok(Self::default())
            }
            Err(err) => {
                ctx.emit_error(DecodeError::unexpected(
                    val,
                    "mouse button and modifiers",
                    err.to_string(),
                ));
                Ok(Self::default())
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DndEdgeViewScroll {
    pub trigger_width: f64,
    pub delay_ms: u16,
    pub max_speed: f64,
}

impl Default for DndEdgeViewScroll {
    fn default() -> Self {
        Self {
            trigger_width: 30., // Taken from GTK 4.
            delay_ms: 100,
            max_speed: 1500.,
        }
    }
}

#[derive(knuffel::Decode, Debug, Clone, Copy, PartialEq)]
pub struct DndEdgeViewScrollPart {
    #[knuffel(child, unwrap(argument))]
    pub trigger_width: Option<FloatOrInt<0, 65535>>,
    #[knuffel(child, unwrap(argument))]
    pub delay_ms: Option<u16>,
    #[knuffel(child, unwrap(argument))]
    pub max_speed: Option<FloatOrInt<0, 1_000_000>>,
}

impl MergeWith<DndEdgeViewScrollPart> for DndEdgeViewScroll {
    fn merge_with(&mut self, part: &DndEdgeViewScrollPart) {
        merge!((self, part), trigger_width, max_speed);
        merge_clone!((self, part), delay_ms);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DndEdgeWorkspaceSwitch {
    pub trigger_height: f64,
    pub delay_ms: u16,
    pub max_speed: f64,
}

impl Default for DndEdgeWorkspaceSwitch {
    fn default() -> Self {
        Self {
            trigger_height: 50.,
            delay_ms: 100,
            max_speed: 1500.,
        }
    }
}

#[derive(knuffel::Decode, Debug, Clone, Copy, PartialEq)]
pub struct DndEdgeWorkspaceSwitchPart {
    #[knuffel(child, unwrap(argument))]
    pub trigger_height: Option<FloatOrInt<0, 65535>>,
    #[knuffel(child, unwrap(argument))]
    pub delay_ms: Option<u16>,
    #[knuffel(child, unwrap(argument))]
    pub max_speed: Option<FloatOrInt<0, 1_000_000>>,
}

impl MergeWith<DndEdgeWorkspaceSwitchPart> for DndEdgeWorkspaceSwitch {
    fn merge_with(&mut self, part: &DndEdgeWorkspaceSwitchPart) {
        merge!((self, part), trigger_height, max_speed);
        merge_clone!((self, part), delay_ms);
    }
}

#[derive(knuffel::Decode, Debug, Default, Clone, Copy, PartialEq)]
pub struct HotCorners {
    #[knuffel(child)]
    pub off: bool,
    #[knuffel(child)]
    pub top_left: bool,
    #[knuffel(child)]
    pub top_right: bool,
    #[knuffel(child)]
    pub bottom_left: bool,
    #[knuffel(child)]
    pub bottom_right: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn default_mouse_navigation() {
        for text in ["", include_str!("../../resources/default-config.kdl")] {
            let config = Config::parse_mem(text).unwrap();
            assert_eq!(config.gestures.mouse_navigation, MouseNavigation::default());
            assert_eq!(
                config.gestures.mouse_navigation.0,
                Key {
                    trigger: Trigger::MouseMiddle,
                    modifiers: Modifiers::COMPOSITOR,
                }
            );
        }
    }

    #[test]
    fn parse_mouse_navigation() {
        let cases = [
            ("MouseLeft", Trigger::MouseLeft, Modifiers::empty()),
            ("Ctrl+MouseRight", Trigger::MouseRight, Modifiers::CTRL),
            (
                "Mod+MouseMiddle",
                Trigger::MouseMiddle,
                Modifiers::COMPOSITOR,
            ),
            ("Alt+MouseBack", Trigger::MouseBack, Modifiers::ALT),
            ("MouseForward", Trigger::MouseForward, Modifiers::empty()),
            (
                "Ctrl+Shift+MouseForward",
                Trigger::MouseForward,
                Modifiers::CTRL | Modifiers::SHIFT,
            ),
        ];

        for (name, trigger, modifiers) in cases {
            let text = format!("gestures {{\n    mouse-navigation \"{name}\"\n}}");
            let config = Config::parse_mem(&text).unwrap();
            assert_eq!(
                config.gestures.mouse_navigation.0,
                Key { trigger, modifiers },
                "{name}"
            );
        }
    }

    #[test]
    fn reject_non_button_mouse_navigation() {
        for name in [
            "A",
            "WheelScrollDown",
            "TouchpadScrollUp",
            "Hyper+MouseForward",
        ] {
            let text = format!("gestures {{\n    mouse-navigation \"{name}\"\n}}");
            assert!(Config::parse_mem(&text).is_err(), "{name}");
        }
    }
}
