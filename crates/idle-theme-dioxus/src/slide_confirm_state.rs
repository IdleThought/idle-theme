//! Pure state machine and types for [`crate::slide_confirm::ItSlideToConfirm`].

use crate::controls_buttons::ItButtonVariant;

/// Minimum horizontal travel ratio (`92%`) required to arm and confirm on release.
pub const SLIDE_CONFIRM_THRESHOLD: f64 = 0.92;
/// Number of repeated `Enter`/`Space` or `ArrowRight` steps needed to reach confirmation.
pub const KEYBOARD_HOLD_STEPS: u8 = 5;

pub(crate) const DEFAULT_TRAVEL_PX: f64 = 220.0;

/// Visual tone variants for [`crate::slide_confirm::ItSlideToConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSlideConfirmVariant {
    #[default]
    Default,
    Danger,
}

impl ItSlideConfirmVariant {
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Danger => "is-danger",
        }
    }

    pub(crate) const fn confirm_button_variant(self) -> ItButtonVariant {
        match self {
            Self::Default => ItButtonVariant::Primary,
            Self::Danger => ItButtonVariant::Danger,
        }
    }
}

/// Transition outcome emitted by [`ItSlideConfirmState`] handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlideConfirmOutcome {
    /// Input was ignored or caused no confirmation transition.
    Idle,
    /// Drag or keyboard hold progressed without confirming yet.
    InProgress,
    /// Confirmation threshold was satisfied exactly once.
    Confirmed,
    /// Active drag, hold, or assist prompt was cancelled and snapped back.
    Cancelled,
}

/// Normalized keyboard actions consumed by [`ItSlideConfirmState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlideKeyAction {
    Enter,
    Space,
    ArrowRight,
    ArrowLeft,
    Escape,
    Other,
}

/// Pure, unit-testable state machine enforcing deliberate confirmation for `ItSlideToConfirm`.
#[derive(Debug, Clone, PartialEq)]
pub struct ItSlideConfirmState {
    progress: f64,
    dragging: bool,
    active_pointer_id: Option<i32>,
    drag_start_x: f64,
    track_travel_px: f64,
    confirmed: bool,
    keyboard_hold_steps: u8,
    keyboard_assist_armed: bool,
    pub(crate) reset_gen: u64,
    announcement: &'static str,
}

impl Default for ItSlideConfirmState {
    fn default() -> Self {
        Self::new(0)
    }
}

impl ItSlideConfirmState {
    /// Creates an idle state bound to `reset_gen`.
    #[must_use]
    pub const fn new(reset_gen: u64) -> Self {
        Self {
            progress: 0.0,
            dragging: false,
            active_pointer_id: None,
            drag_start_x: 0.0,
            track_travel_px: DEFAULT_TRAVEL_PX,
            confirmed: false,
            keyboard_hold_steps: 0,
            keyboard_assist_armed: false,
            reset_gen,
            announcement: "",
        }
    }

    /// Returns clamped drag/hold progress in `0.0..=1.0`.
    #[must_use]
    pub const fn progress_ratio(&self) -> f64 {
        self.progress
    }

    /// Returns clamped progress percentage in `0.0..=100.0`.
    #[must_use]
    pub fn progress_pct(&self) -> f64 {
        (self.progress * 100.0).clamp(0.0, 100.0)
    }

    /// Returns rounded integer progress in `0..=100` for `aria-valuenow`.
    #[must_use]
    pub fn progress_int(&self) -> u8 {
        self.progress_pct().round().clamp(0.0, 100.0) as u8
    }

    /// Returns `true` while a pointer drag gesture is active.
    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Returns `true` once progress meets [`SLIDE_CONFIRM_THRESHOLD`] prior to lock.
    #[must_use]
    pub fn is_armed(&self) -> bool {
        !self.confirmed && self.progress >= SLIDE_CONFIRM_THRESHOLD
    }

    /// Returns `true` after confirmation has fired and locked.
    #[must_use]
    pub const fn is_confirmed(&self) -> bool {
        self.confirmed
    }

    /// Returns `true` when the accessible 2-step keyboard confirmation bar is armed.
    #[must_use]
    pub const fn is_keyboard_armed(&self) -> bool {
        self.keyboard_assist_armed
    }

    /// Returns the latest polite ARIA live-region announcement text.
    #[must_use]
    pub const fn announcement(&self) -> &'static str {
        self.announcement
    }

    /// Resets transient and confirmed state whenever `reset_gen` changes.
    pub fn sync_reset_gen(&mut self, reset_gen: u64) -> bool {
        if reset_gen == self.reset_gen {
            return false;
        }
        *self = Self::new(reset_gen);
        true
    }

    /// Mirrors legacy parent-driven `confirmed: bool` updates without overriding local locks.
    pub fn sync_external_confirmed(&mut self, prev: bool, curr: bool) {
        if prev && !curr {
            *self = Self::new(self.reset_gen);
        } else if curr && !self.confirmed {
            self.progress = 1.0;
            self.dragging = false;
            self.active_pointer_id = None;
            self.keyboard_hold_steps = 0;
            self.keyboard_assist_armed = false;
            self.confirmed = true;
            self.announcement = "Confirmed";
        }
    }

    fn is_active_pointer(&self, pid: i32, disabled: bool) -> bool {
        !disabled && !self.confirmed && self.dragging && self.active_pointer_id == Some(pid)
    }
    fn drag_ratio(&self, x: f64) -> f64 {
        ((x - self.drag_start_x) / self.track_travel_px).clamp(0.0, 1.0)
    }
    pub(crate) fn would_handle_pointer_down(&self, client_x: f64, disabled: bool) -> bool {
        !disabled && !self.confirmed && client_x.is_finite()
    }
    pub(crate) fn would_handle_pointer_move(&self, pid: i32, x: f64, disabled: bool) -> bool {
        if !self.is_active_pointer(pid, disabled) || !x.is_finite() {
            return false;
        }
        let ratio = self.drag_ratio(x);
        ratio != self.progress
            || (ratio >= SLIDE_CONFIRM_THRESHOLD && self.announcement != "Release to confirm")
    }
    pub(crate) fn would_handle_pointer_up(&self, pid: i32, disabled: bool) -> bool {
        self.is_active_pointer(pid, disabled)
    }
    pub(crate) fn would_handle_pointer_cancel(&self, pid: Option<i32>) -> bool {
        self.dragging && pid.is_none_or(|id| self.active_pointer_id == Some(id))
    }
    pub(crate) fn would_handle_key_down(&self, action: SlideKeyAction, disabled: bool) -> bool {
        if disabled || self.confirmed || matches!(action, SlideKeyAction::Other) {
            return false;
        }
        !matches!(action, SlideKeyAction::Escape)
            || self.dragging
            || self.keyboard_assist_armed
            || self.progress > 0.0
    }
    pub(crate) fn would_handle_key_up(&self, action: SlideKeyAction, disabled: bool) -> bool {
        !disabled
            && !self.confirmed
            && self.keyboard_hold_steps > 0
            && matches!(action, SlideKeyAction::Enter | SlideKeyAction::Space)
    }

    /// Begins tracking a horizontal drag gesture on the thumb.
    pub fn pointer_down(
        &mut self,
        pointer_id: i32,
        client_x: f64,
        track_travel_px: f64,
        disabled: bool,
    ) -> SlideConfirmOutcome {
        if disabled || self.confirmed || !client_x.is_finite() {
            return SlideConfirmOutcome::Idle;
        }
        self.dragging = true;
        self.active_pointer_id = Some(pointer_id);
        self.drag_start_x = client_x;
        self.track_travel_px = if track_travel_px.is_finite() && track_travel_px > 1.0 {
            track_travel_px
        } else {
            DEFAULT_TRAVEL_PX
        };
        self.progress = 0.0;
        self.keyboard_hold_steps = 0;
        self.keyboard_assist_armed = false;
        self.announcement = "Slide right to confirm";
        SlideConfirmOutcome::InProgress
    }

    /// Advances drag progress strictly for the active pointer ID.
    pub fn pointer_move(
        &mut self,
        pointer_id: i32,
        client_x: f64,
        disabled: bool,
    ) -> SlideConfirmOutcome {
        if !self.is_active_pointer(pointer_id, disabled) || !client_x.is_finite() {
            return SlideConfirmOutcome::Idle;
        }
        let ratio = self.drag_ratio(client_x);
        self.progress = ratio;
        if ratio >= SLIDE_CONFIRM_THRESHOLD {
            self.announcement = "Release to confirm";
        }
        SlideConfirmOutcome::InProgress
    }

    /// Finalizes the active drag; confirms once at `>= 92%`, arms single-pointer assist on tap.
    pub fn pointer_up(&mut self, pointer_id: i32, disabled: bool) -> SlideConfirmOutcome {
        if !self.is_active_pointer(pointer_id, disabled) {
            return SlideConfirmOutcome::Idle;
        }
        self.dragging = false;
        self.active_pointer_id = None;
        if self.progress >= SLIDE_CONFIRM_THRESHOLD {
            self.lock_confirmed()
        } else if self.progress < 0.03 {
            // WCAG 2.5.7 single-pointer click/tap alternative to dragging.
            self.progress = 0.0;
            self.keyboard_assist_armed = true;
            self.announcement = "Tap Confirm below to finish or Cancel";
            SlideConfirmOutcome::InProgress
        } else {
            self.progress = 0.0;
            self.announcement = "Slide cancelled; returned to start";
            SlideConfirmOutcome::Cancelled
        }
    }

    /// Cancels the active drag gesture and snaps back to `0%`.
    pub fn pointer_cancel(&mut self, pointer_id: Option<i32>) -> SlideConfirmOutcome {
        if !self.dragging {
            return SlideConfirmOutcome::Idle;
        }
        if let Some(id) = pointer_id
            && self.active_pointer_id != Some(id)
        {
            return SlideConfirmOutcome::Idle;
        }
        self.dragging = false;
        self.active_pointer_id = None;
        self.progress = 0.0;
        self.announcement = "Slide cancelled; returned to start";
        SlideConfirmOutcome::Cancelled
    }

    /// Handles keyboard hold, arrow stepping, 2-step arming, and conditional Escape cancel.
    pub fn key_down(
        &mut self,
        action: SlideKeyAction,
        is_repeat: bool,
        disabled: bool,
    ) -> SlideConfirmOutcome {
        if disabled || self.confirmed {
            return SlideConfirmOutcome::Idle;
        }
        match action {
            SlideKeyAction::Escape => {
                if self.dragging || self.keyboard_assist_armed || self.progress > 0.0 {
                    self.cancel()
                } else {
                    SlideConfirmOutcome::Idle
                }
            }
            SlideKeyAction::Enter | SlideKeyAction::Space => self.advance_hold(is_repeat),
            SlideKeyAction::ArrowRight => self.step_progress(true),
            SlideKeyAction::ArrowLeft => self.step_progress(false),
            SlideKeyAction::Other => SlideConfirmOutcome::Idle,
        }
    }

    /// Snaps unconfirmed hold progress back while preserving the 2-step assist bar.
    pub fn key_up(&mut self, action: SlideKeyAction, disabled: bool) -> SlideConfirmOutcome {
        if disabled || self.confirmed {
            return SlideConfirmOutcome::Idle;
        }
        if matches!(action, SlideKeyAction::Enter | SlideKeyAction::Space)
            && self.keyboard_hold_steps > 0
        {
            self.keyboard_hold_steps = 0;
            self.progress = 0.0;
            self.announcement = "Hold released; activate Confirm below to finish or Cancel";
            SlideConfirmOutcome::Cancelled
        } else {
            SlideConfirmOutcome::Idle
        }
    }

    /// Confirms once through the explicit 2-step accessible keyboard confirmation fallback.
    pub fn confirm_keyboard_assist(&mut self, disabled: bool) -> SlideConfirmOutcome {
        if disabled || self.confirmed || !self.keyboard_assist_armed {
            return SlideConfirmOutcome::Idle;
        }
        self.lock_confirmed()
    }

    /// Clears all transient drag, hold, and assist state and returns to `0%`.
    pub fn cancel(&mut self) -> SlideConfirmOutcome {
        self.progress = 0.0;
        self.dragging = false;
        self.active_pointer_id = None;
        self.keyboard_hold_steps = 0;
        self.keyboard_assist_armed = false;
        self.announcement = "Confirmation cancelled";
        SlideConfirmOutcome::Cancelled
    }

    fn advance_hold(&mut self, is_repeat: bool) -> SlideConfirmOutcome {
        if !is_repeat {
            self.keyboard_assist_armed = true;
            self.keyboard_hold_steps = 1;
            self.progress = 1.0 / f64::from(KEYBOARD_HOLD_STEPS);
            self.announcement = "Hold Enter or Space to confirm, or activate Confirm below";
            return SlideConfirmOutcome::InProgress;
        }
        self.keyboard_hold_steps = self.keyboard_hold_steps.saturating_add(1);
        let ratio = (f64::from(self.keyboard_hold_steps) / f64::from(KEYBOARD_HOLD_STEPS)).min(1.0);
        self.progress = ratio;
        if ratio >= SLIDE_CONFIRM_THRESHOLD {
            self.lock_confirmed()
        } else {
            SlideConfirmOutcome::InProgress
        }
    }

    fn step_progress(&mut self, forward: bool) -> SlideConfirmOutcome {
        let step = 1.0 / f64::from(KEYBOARD_HOLD_STEPS);
        if forward {
            self.keyboard_assist_armed = true;
            self.progress = (self.progress + step).min(1.0);
            if self.progress >= SLIDE_CONFIRM_THRESHOLD {
                self.lock_confirmed()
            } else {
                self.announcement = "Slide progress increased";
                SlideConfirmOutcome::InProgress
            }
        } else {
            self.progress = (self.progress - step).max(0.0);
            self.announcement = "Slide progress decreased";
            SlideConfirmOutcome::InProgress
        }
    }

    fn lock_confirmed(&mut self) -> SlideConfirmOutcome {
        self.progress = 1.0;
        self.dragging = false;
        self.active_pointer_id = None;
        self.keyboard_hold_steps = 0;
        self.keyboard_assist_armed = false;
        self.confirmed = true;
        self.announcement = "Confirmed";
        SlideConfirmOutcome::Confirmed
    }
}
