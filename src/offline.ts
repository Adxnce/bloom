/**
 * Offline build flag. When true, Bloom never makes network requests:
 * no weather (Open-Meteo), no IP geolocation (ipapi.co / ip-api.com),
 * no announcements (bloom.sehaz.space) and no Google Fonts.
 * Features that need the network are hidden instead of failing.
 */
export const OFFLINE_BUILD = true;
