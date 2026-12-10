# OpenOmsi Launcher — native preview 0.1.0

Independent Avalonia 11 / .NET 8 desktop project. No WebView, browser or production release.

Stage 1A: window shell, background, overlay, official SVG, custom window controls, DI, MVVM and logging. The preview background is a reduced-resolution copy of the supplied artwork, intended to be replaced by the original PNG. SVG includes text and may require its original logo typeface for precise rendering. Outfit, menu, panels, navigation, Steam detection, launching OMSI, news/cache, mod diagnostics and Velopack remain pending.

From this directory: `dotnet test OpenOmsi.Launcher.sln` and `dotnet run --project OpenOmsi.Launcher`.

CI builds on Windows and Linux, tests, publishes a self-contained Windows x64 folder as a temporary artifact. No publishing to GitHub Releases.