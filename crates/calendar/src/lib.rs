use async_trait::async_trait;
use firstfront_core::{
    Booking, BookingRequest, CalendarEvent, CalendarProvider, CoreError, ProviderResult,
    TenantContext,
};
use std::sync::Arc;

pub struct CalendarModule;

impl CalendarModule {
    pub fn new() -> Self {
        Self
    }

    pub async fn create_event(
        &self,
        _event: CalendarEvent,
        _tenant: &TenantContext,
    ) -> ProviderResult<CalendarEvent> {
        Err(CoreError::Calendar("Calendar not implemented".into()))
    }

    pub async fn get_availability(
        &self,
        _calendar_id: &str,
        _start: firstfront_core::chrono::DateTime<firstfront_core::chrono::Utc>,
        _end: firstfront_core::chrono::DateTime<firstfront_core::chrono::Utc>,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<firstfront_core::AvailabilitySlot>> {
        Ok(vec![])
    }

    pub async fn create_booking(
        &self,
        _booking: BookingRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<Booking> {
        Err(CoreError::Calendar("Calendar not implemented".into()))
    }
}
