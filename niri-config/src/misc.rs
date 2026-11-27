use crate::appearance::{Color, WorkspaceShadow, WorkspaceShadowPart, DEFAULT_BACKDROP_COLOR};
use crate::utils::{Flag, MergeWith};
use crate::FloatOrInt;

#[derive(knuffel::Decode, Debug, Clone, PartialEq, Eq)]
pub struct SpawnAtStartup {
    #[knuffel(arguments)]
    pub command: Vec<String>,
}

#[derive(knuffel::Decode, Debug, Clone, PartialEq, Eq)]
pub struct SpawnShAtStartup {
    #[knuffel(argument)]
    pub command: String,
}

#[derive(Debug, PartialEq)]
pub struct Cursor {
    pub xcursor_theme: String,
    pub xcursor_size: u8,
    pub hide_when_typing: bool,
    pub hide_after_inactive_ms: Option<u32>,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            xcursor_theme: String::from("default"),
            xcursor_size: 24,
            hide_when_typing: false,
            hide_after_inactive_ms: None,
        }
    }
}

#[derive(knuffel::Decode, Debug, PartialEq)]
pub struct CursorPart {
    #[knuffel(child, unwrap(argument))]
    pub xcursor_theme: Option<String>,
    #[knuffel(child, unwrap(argument))]
    pub xcursor_size: Option<u8>,
    #[knuffel(child)]
    pub hide_when_typing: Option<Flag>,
    #[knuffel(child, unwrap(argument))]
    pub hide_after_inactive_ms: Option<u32>,
}

impl MergeWith<CursorPart> for Cursor {
    fn merge_with(&mut self, part: &CursorPart) {
        merge_clone!((self, part), xcursor_theme, xcursor_size);
        merge!((self, part), hide_when_typing);
        merge_clone_opt!((self, part), hide_after_inactive_ms);
    }
}

#[derive(knuffel::Decode, Debug, Clone, PartialEq)]
pub struct ScreenshotPath(#[knuffel(argument)] pub Option<String>);

impl Default for ScreenshotPath {
    fn default() -> Self {
        Self(Some(String::from(
            "~/Pictures/Screenshots/Screenshot from %Y-%m-%d %H-%M-%S.png",
        )))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyOverlay {
    pub skip_at_startup: bool,
    pub hide_not_bound: bool,
}

#[derive(knuffel::Decode, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyOverlayPart {
    #[knuffel(child)]
    pub skip_at_startup: Option<Flag>,
    #[knuffel(child)]
    pub hide_not_bound: Option<Flag>,
}

impl MergeWith<HotkeyOverlayPart> for HotkeyOverlay {
    fn merge_with(&mut self, part: &HotkeyOverlayPart) {
        merge!((self, part), skip_at_startup, hide_not_bound);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ConfigNotification {
    pub disable_failed: bool,
}

#[derive(knuffel::Decode, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ConfigNotificationPart {
    #[knuffel(child)]
    pub disable_failed: Option<Flag>,
}

impl MergeWith<ConfigNotificationPart> for ConfigNotification {
    fn merge_with(&mut self, part: &ConfigNotificationPart) {
        merge!((self, part), disable_failed);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Clipboard {
    pub disable_primary: bool,
}

#[derive(knuffel::Decode, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardPart {
    #[knuffel(child)]
    pub disable_primary: Option<Flag>,
}

impl MergeWith<ClipboardPart> for Clipboard {
    fn merge_with(&mut self, part: &ClipboardPart) {
        merge!((self, part), disable_primary);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Overview {
    pub zoom: f64,
    pub backdrop_color: Color,
    pub workspace_shadow: WorkspaceShadow,
    /// Optional zoom presets for cycling. If None/empty, zoom cycling is disabled.
    pub zoom_presets: Option<Vec<f64>>,
    pub zoom_remember_last: bool,
}

impl Default for Overview {
    fn default() -> Self {
        Self {
            zoom: 0.5,
            backdrop_color: DEFAULT_BACKDROP_COLOR,
            workspace_shadow: WorkspaceShadow::default(),
            zoom_presets: None,
            zoom_remember_last: true,
        }
    }
}

/// Wrapper for parsing zoom presets from KDL arguments.
/// Usage: `zoom-presets 0.5 0.25 0.1`
#[derive(knuffel::Decode, Debug, Clone, PartialEq)]
pub struct ZoomPresets(#[knuffel(arguments)] pub Vec<ZoomPreset>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoomPreset(pub f64);

impl<S: knuffel::traits::ErrorSpan> knuffel::DecodeScalar<S> for ZoomPreset {
    fn type_check(
        type_name: &Option<knuffel::span::Spanned<knuffel::ast::TypeName, S>>,
        ctx: &mut knuffel::decode::Context<S>,
    ) {
        <FloatOrInt<0, 1> as knuffel::DecodeScalar<S>>::type_check(type_name, ctx);
    }

    fn raw_decode(
        val: &knuffel::span::Spanned<knuffel::ast::Literal, S>,
        ctx: &mut knuffel::decode::Context<S>,
    ) -> Result<Self, knuffel::errors::DecodeError<S>> {
        let value = <FloatOrInt<0, 1> as knuffel::DecodeScalar<S>>::raw_decode(val, ctx)?.0;
        if !value.is_finite() || !(0.0001..=0.75).contains(&value) {
            return Err(knuffel::errors::DecodeError::conversion(
                val,
                "zoom preset must be a finite number between 0.0001 and 0.75",
            ));
        }
        Ok(Self(value))
    }
}

#[derive(knuffel::Decode, Debug, Clone, PartialEq)]
pub struct OverviewPart {
    #[knuffel(child, unwrap(argument))]
    pub zoom: Option<FloatOrInt<0, 1>>,
    #[knuffel(child)]
    pub backdrop_color: Option<Color>,
    #[knuffel(child)]
    pub workspace_shadow: Option<WorkspaceShadowPart>,
    #[knuffel(child)]
    pub zoom_presets: Option<ZoomPresets>,
    #[knuffel(child)]
    pub zoom_remember_last: Option<Flag>,
}

impl MergeWith<OverviewPart> for Overview {
    fn merge_with(&mut self, part: &OverviewPart) {
        merge!((self, part), zoom, workspace_shadow);
        merge_clone!((self, part), backdrop_color);
        if let Some(presets) = &part.zoom_presets {
            self.zoom_presets = Some(presets.0.iter().map(|p| p.0).collect());
        }
        merge!((self, part), zoom_remember_last);
    }
}

#[derive(knuffel::Decode, Debug, Default, Clone, PartialEq, Eq)]
pub struct Environment(#[knuffel(children)] pub Vec<EnvironmentVariable>);

#[derive(knuffel::Decode, Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentVariable {
    #[knuffel(node_name)]
    pub name: String,
    #[knuffel(argument)]
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XwaylandSatellite {
    pub off: bool,
    pub path: String,
}

impl Default for XwaylandSatellite {
    fn default() -> Self {
        Self {
            off: false,
            path: String::from("xwayland-satellite"),
        }
    }
}

#[derive(knuffel::Decode, Debug, Clone, PartialEq, Eq)]
pub struct XwaylandSatellitePart {
    #[knuffel(child)]
    pub off: bool,
    #[knuffel(child)]
    pub on: bool,
    #[knuffel(child, unwrap(argument))]
    pub path: Option<String>,
}

impl MergeWith<XwaylandSatellitePart> for XwaylandSatellite {
    fn merge_with(&mut self, part: &XwaylandSatellitePart) {
        self.off |= part.off;
        if part.on {
            self.off = false;
        }

        merge_clone!((self, part), path);
    }
}

#[cfg(test)]
mod overview_zoom_tests {
    use crate::binds::{Action, Modifiers, Trigger};
    use crate::Config;

    #[test]
    fn parse_animated_ctrl_wheel_overview_zoom() {
        let config = Config::parse_mem(
            r#"
            overview {
                zoom-presets 0.75 0.5 0.25 0.1 0.0001
                zoom-remember-last false
            }
            animations {
                overview-zoom {
                    spring damping-ratio=1.0 stiffness=800 epsilon=0.0001
                }
            }
            binds {
                Ctrl+WheelScrollUp cooldown-ms=100 { overview-zoom-in; }
                Ctrl+WheelScrollDown cooldown-ms=100 { overview-zoom-out; }
                Ctrl+Z { overview-zoom-cycle reverse=true; }
            }
            gestures { mouse-navigation "MouseForward"; }
        "#,
        )
        .unwrap();
        assert_eq!(
            config.overview.zoom_presets.as_deref(),
            Some(&[0.75, 0.5, 0.25, 0.1, 0.0001][..])
        );
        assert!(!config.overview.zoom_remember_last);
        assert!(!config.animations.overview_zoom.0.off);
        for (bind, trigger, action) in [
            (
                &config.binds.0[0],
                Trigger::WheelScrollUp,
                Action::OverviewZoomIn,
            ),
            (
                &config.binds.0[1],
                Trigger::WheelScrollDown,
                Action::OverviewZoomOut,
            ),
            (
                &config.binds.0[2],
                config.binds.0[2].key.trigger,
                Action::OverviewZoomCycle(true),
            ),
        ] {
            assert_eq!(bind.key.modifiers, Modifiers::CTRL);
            assert_eq!(bind.key.trigger, trigger);
            assert_eq!(bind.action, action);
        }
        assert_eq!(
            config.gestures.mouse_navigation.0.trigger,
            Trigger::MouseForward
        );
    }

    #[test]
    fn reject_invalid_overview_zoom_presets() {
        for value in [
            "0", "-0.1", "0.00001", "0.7501", "1", "1e999", "nan", "inf", "\"NaN\"",
        ] {
            let text = format!("overview {{ zoom-presets {value}; }}");
            assert!(Config::parse_mem(&text).is_err(), "accepted {value}");
        }
    }

    #[test]
    fn allow_empty_unordered_and_duplicate_zoom_presets() {
        let config = Config::parse_mem("overview { zoom-presets; }").unwrap();
        assert_eq!(config.overview.zoom_presets, Some(vec![]));
        let config = Config::parse_mem("overview { zoom-presets 0.1 0.5 0.1; }").unwrap();
        assert_eq!(config.overview.zoom_presets, Some(vec![0.1, 0.5, 0.1]));
        assert!(Config::default().overview.zoom_presets.is_none());
    }
}
