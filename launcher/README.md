# OpenOmsi Launcher — preview 0.2
Native Avalonia/.NET 8. No Steam account or license gate: detection via Steam is a convenience, manual folder only needs Omsi.exe. Does not modify the game's protections.
F11 toggles fullscreen. Settings in AppData/OpenOmsi/settings.json.
News JSON: {"version":"0.2","title":"Title","summary":"Summary"}. HTTPS only, cached offline. Preview fixture is separate. Diagnostics are explicitly simulated.
Artwork: the original supplied WebP images are embedded and copied to the portable output. Optional local overrides: place bg.png and update-preview.png in Assets/Backgrounds next to the executable. No image downloads are required. F11 remains available without labels on the home screen.
Velopack checks configured HTTPS feed for installed builds; portable preview deliberately does not download/apply updates or publish releases.
Build/test: dotnet test OpenOmsi.Launcher.sln. CI publishes preview artifact only.