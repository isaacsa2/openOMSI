using Avalonia.Media.Imaging;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using OpenOmsi.Launcher.Models;
using OpenOmsi.Launcher.Services;
using Serilog;
namespace OpenOmsi.Launcher.ViewModels;

public sealed partial class MainWindowViewModel : ObservableObject
{
    private readonly INavigationService nav;
    private readonly ISettingsService settings;
    private readonly IGameDiscovery discovery;
    private readonly IGameLauncher game;
    private readonly INewsService news;
    private readonly IPreviewNewsService preview;
    private readonly IDesktopService desktop;
    private readonly IUpdateService updates;
    private readonly ILogger log;
    private readonly IModDiagnosticsService diagnostics;

    public MainWindowViewModel(INavigationService nav, ISettingsService settings, IGameDiscovery discovery,
        IGameLauncher game, INewsService news, IPreviewNewsService preview, IDesktopService desktop,
        IUpdateService updates, IModDiagnosticsService diagnostics, ArtworkService artwork, ILogger log)
    {
        this.nav=nav; this.settings=settings; this.discovery=discovery; this.game=game; this.news=news;
        this.preview=preview; this.desktop=desktop; this.updates=updates; this.log=log; this.diagnostics=diagnostics;
        Release = preview.Get();
        Issues = diagnostics.GetIssues(null);
        BackgroundImage = artwork.Load("bg.png", "bg.webp", "bg-highres.jpg");
        NewsImage = artwork.Load("update-preview.png", "update-preview.webp", "update-preview.jpg");
        nav.Changed += (_, _) => {
            OnPropertyChanged(nameof(IsHome)); OnPropertyChanged(nameof(HasHomeStatus)); OnPropertyChanged(nameof(IsPage)); OnPropertyChanged(nameof(PageTitle));
            OnPropertyChanged(nameof(IsSettings)); OnPropertyChanged(nameof(IsMods)); OnPropertyChanged(nameof(IsPlay));
            OnPropertyChanged(nameof(IsCommunity)); OnPropertyChanged(nameof(IsPlaceholder));
        };
    }
    public string Title => "OpenOmsi Launcher";
    public bool IsHome => nav.Current == LauncherPage.Home;
    public bool IsPage => !IsHome;
    public bool IsSettings => nav.Current == LauncherPage.Settings;
    public bool IsMods => nav.Current == LauncherPage.Mods;
    public bool IsPlay => nav.Current == LauncherPage.Play;
    public bool IsCommunity => nav.Current == LauncherPage.Community;
    public bool IsPlaceholder => nav.Current is LauncherPage.Maps or LauncherPage.Buses or LauncherPage.Credits;
    public string PageTitle => nav.Current switch
    {
        LauncherPage.Play => "JOGAR", LauncherPage.Maps => "MAPAS", LauncherPage.Buses => "ÔNIBUS",
        LauncherPage.Mods => "MODS", LauncherPage.Community => "COMUNIDADE", LauncherPage.Settings => "CONFIGURAÇÕES",
        LauncherPage.Credits => "CRÉDITOS", _ => "INÍCIO"
    };
    public Bitmap? BackgroundImage { get; }
    public Bitmap? NewsImage { get; }
    [ObservableProperty] private ReleaseNote release;
    [ObservableProperty] private IReadOnlyList<ModIssue> issues;
    public IEnumerable<ModIssue> HomeIssues => Issues.Take(2);
    public bool HasMoreIssues => Issues.Count > 2;
    partial void OnIssuesChanged(IReadOnlyList<ModIssue> value)
    { OnPropertyChanged(nameof(HomeIssues)); OnPropertyChanged(nameof(HasMoreIssues)); }
    [ObservableProperty] private string gameDirectory = "";
    [ObservableProperty] private string newsUrl = "";
    [ObservableProperty] private string updateUrl = "";
    [ObservableProperty] private string discordUrl = "";
    [ObservableProperty] private string status = "";
    public bool HasHomeStatus => IsHome && !string.IsNullOrWhiteSpace(Status);
    partial void OnStatusChanged(string value) => OnPropertyChanged(nameof(HasHomeStatus));
    [ObservableProperty] private bool initialized;
    public async Task InitializeAsync()
    {
        try
        {
            var saved = await settings.LoadAsync();
            GameDirectory = saved.OmsiDirectory ?? "";
            NewsUrl = saved.NewsUrl ?? ""; UpdateUrl = saved.UpdateUrl ?? ""; DiscordUrl = saved.DiscordUrl ?? "";
            if (!discovery.IsValid(GameDirectory))
            {
                var detected = await Task.Run(discovery.Detect);
                if (detected is not null) { GameDirectory = detected; await PersistAsync(); }
            }
            Issues = diagnostics.GetIssues(GameDirectory);
            Initialized = true;
            Release = await news.GetAsync(NewsUrl) ?? preview.Get();
        }
        catch (Exception ex) { Fail(ex, "Não foi possível carregar as configurações."); }
        finally { Initialized = true; }
    }
    private Task PersistAsync() => settings.SaveAsync(new(GameDirectory, NewsUrl, UpdateUrl, DiscordUrl));
    private void Fail(Exception ex, string message) { log.Warning(ex, "{Message}", message); Status = message; }
    [RelayCommand] private void Navigate(string? page)
    { if (Enum.TryParse<LauncherPage>(page, out var target)) { nav.Navigate(target); Status = ""; } }
    [RelayCommand] private void Back() { nav.Back(); Status = ""; }
    [RelayCommand] private void Exit() => desktop.Exit();
    [RelayCommand] private async Task ChooseFolderAsync()
    {
        try
        {
            var path = await desktop.PickFolderAsync();
            if (path is null) return;
            if (!discovery.IsValid(path)) { Status = "Selecione a pasta que contém Omsi.exe."; return; }
            GameDirectory = path; await PersistAsync(); Status = "Pasta salva.";
        }
        catch (Exception ex) { Fail(ex, "Não foi possível selecionar a pasta."); }
    }
    [RelayCommand] private async Task DetectAsync()
    {
        try
        {
            var path = await Task.Run(discovery.Detect);
            if (path is null) { Status = "Steam não encontrou o jogo. Você pode escolher qualquer instalação local."; return; }
            GameDirectory = path; await PersistAsync(); Status = "Instalação encontrada.";
        }
        catch (Exception ex) { Fail(ex, "Não foi possível detectar o jogo."); }
    }
    [RelayCommand] private async Task SaveAsync()
    {
        try
        {
            if (!string.IsNullOrWhiteSpace(GameDirectory) && !discovery.IsValid(GameDirectory))
            { Status = "A pasta informada não contém Omsi.exe."; return; }
            await PersistAsync(); Status = "Configurações salvas.";
            Release = await news.GetAsync(NewsUrl) ?? preview.Get();
        }
        catch (Exception ex) { Fail(ex, "Não foi possível salvar as configurações."); }
    }
    [RelayCommand] private async Task PlayAsync()
    {
        try
        {
            if (!discovery.IsValid(GameDirectory)) { nav.Navigate(LauncherPage.Play); Status = "Escolha a pasta que contém Omsi.exe."; return; }
            await PersistAsync(); game.Launch(GameDirectory); Status = "OMSI 2 iniciado.";
        }
        catch (Exception ex) { Fail(ex, "Não foi possível iniciar o OMSI 2. Verifique a pasta e as permissões."); }
    }
    [RelayCommand] private async Task CheckUpdatesAsync()
    {
        try { Status = await updates.CheckAsync(UpdateUrl); }
        catch (Exception ex) { Fail(ex, "Não foi possível verificar atualizações."); }
    }
    [RelayCommand] private void OpenGithub()
    { try { desktop.OpenLink("https://github.com/isaacsa2/openOMSI"); } catch (Exception ex) { Fail(ex,"Não foi possível abrir o GitHub."); } }
    [RelayCommand] private void OpenDiscord()
    {
        if (string.IsNullOrWhiteSpace(DiscordUrl)) { nav.Navigate(LauncherPage.Community); Status = "Configure o convite oficial do Discord nas configurações."; return; }
        try { desktop.OpenLink(DiscordUrl); } catch (Exception ex) { Fail(ex,"Não foi possível abrir o Discord."); }
    }
}