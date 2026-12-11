use firstfront_calendar_caldav::CalDAVProvider;
use firstfront_core::{
    Booking, BookingRequest, CalendarEvent, CalendarProvider, CoreError, ProviderResult,
    TenantContext,
};
use std::sync::Arc;

pub struct CalendarModule {
    provider: Arc<CalDAVProvider>,
}

impl CalendarModule {
    pub fn new(provider: Arc<CalDAVProvider>) -> Self {
        Self { provider }
    }

    pub async fn create_event(
        &self,
        event: CalendarEvent,
        tenant: &TenantContext,
    ) -> ProviderResult<CalendarEvent> {
        self.provider.create_event(event, tenant).await
    }

    pub async fn get_availability(
        &self,
        calendar_id: &str,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<firstfront_core::AvailabilitySlot>> {
        self.provider
            .get_availability(calendar_id, start, end, tenant)
            .await
    }

    pub async fn create_booking(
        &self,
        booking: BookingRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Booking> {
        self.provider.create_booking(booking, tenant).await
    }
}
