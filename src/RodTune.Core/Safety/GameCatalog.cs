namespace RodTune.Core.Safety;

public static class GameCatalog
{
    public static readonly (string Id, string Name, string[] Tokens, string[] Tips)[] Games =
    [
        ("marvel-rivals", "Marvel Rivals", ["marvel rivals", "marvelrivals"],
        [
            "Use exclusive fullscreen or a stable borderless mode, then the monitor's highest refresh rate.",
            "Let shaders precompile on first launch, and cap FPS a few frames below refresh if 1% lows hitch.",
            "Keep the game on an SSD. Shader compile stutter is worse on HDDs."
        ]),
        ("valorant", "Valorant", ["valorant"],
        [
            "Turn on Reflex if the GPU supports it, and keep Vanguard untouched.",
            "Use the highest refresh rate and disable extra overlays.",
            "Keep Multithreaded Rendering on."
        ]),
        ("cs2", "CS2", ["counter-strike 2", "counter strike 2", "cs2"],
        [
            "Use fullscreen and the highest refresh rate.",
            "NVIDIA Reflex On plus Boost helps latency on supported GPUs. AMD Anti-Lag is the AMD equivalent.",
            "Keep the install on an SSD so map loads and 1% lows stay stable."
        ]),
        ("apex", "Apex Legends", ["apex legends", "apexlegends"],
        [
            "Use fullscreen and cap FPS near refresh if the GPU spikes.",
            "Disable extra overlays that hook the game.",
            "Install Apex on an SSD. HDD installs hitch during fights."
        ]),
        ("fortnite", "Fortnite", ["fortnite"],
        [
            "In Epic Games Launcher, open Fortnite, the three dots, Options, and turn Pre-download Streamed Assets on.",
            "Clear DXCache with RodTune, then let DirectX 12 finish shader caching before judging stutter. Performance Mode is the fallback if DX12 still hitches.",
            "Use the highest refresh rate and turn off unused overlays.",
            "Keep Fortnite on an SSD.",
            "If this PC has a Realtek Gaming 2.5GbE adapter, update that NIC driver and disable Energy-Efficient Ethernet. That combination is a known Fortnite stutter fix."
        ]),
        ("tarkov", "Escape from Tarkov", ["escape from tarkov", "escapefromtarkov", "battlestate"],
        [
            "Tarkov is CPU and RAM heavy. XMP or EXPO and 32 GB help 1% lows.",
            "Install on an SSD. HDD installs hitch when streaming loot and players.",
            "Use the monitor's highest refresh rate."
        ]),
        ("cod", "Call of Duty / Warzone", ["call of duty", "warzone", "cod hq", "modern warfare"],
        [
            "Use DirectX 12, then let shader precompile finish before judging stutter.",
            "Exclusive fullscreen is usually steadier than borderless if the game allows it.",
            "Keep the install on an SSD. Warzone streaming hitch is worse on HDDs.",
            "Use the highest refresh rate and a sensible FPS cap."
        ]),
        ("overwatch", "Overwatch 2", ["overwatch"],
        [
            "Use fullscreen and the highest refresh rate.",
            "NVIDIA Reflex On is a good default on supported GPUs. AMD Anti-Lag is the AMD equivalent.",
            "Keep the install on an SSD."
        ]),
        ("deadlock", "Deadlock", ["deadlock"],
        [
            "Use the highest refresh rate and a stable FPS cap.",
            "Keep Deadlock on an SSD.",
            "Close extra launchers before ranked games."
        ]),
        ("r6", "Rainbow Six Siege", ["rainbow six", "rainbowsix", "tom clancy's rainbow"],
        [
            "Use fullscreen and the highest refresh rate.",
            "Vulkan or DirectX can differ by GPU. Keep the smoother one.",
            "Install Siege on an SSD."
        ]),
        ("lol", "League of Legends", ["league of legends", "leagueoflegends"],
        [
            "Cap FPS at or near refresh for steadier frame times.",
            "Keep the client and game on an SSD.",
            "Close extra overlays before ranked."
        ]),
        ("rocket-league", "Rocket League", ["rocket league", "rocketleague"],
        [
            "Use the highest refresh rate. Rocket League benefits a lot from 144 Hz and up.",
            "Keep the install on an SSD.",
            "Turn off extra overlays if input feels delayed."
        ])
    ];

    public static bool TryMatch(string? text, out string id, out string name)
    {
        id = "";
        name = "";
        if (string.IsNullOrWhiteSpace(text))
        {
            return false;
        }

        var haystack = text.ToLowerInvariant();
        foreach (var game in Games)
        {
            if (game.Tokens.Any(token => haystack.Contains(token, StringComparison.Ordinal)))
            {
                id = game.Id;
                name = game.Name;
                return true;
            }
        }

        return false;
    }

    public static string[] TipsFor(string id) =>
        Games.FirstOrDefault(g => g.Id == id).Tips ?? [];
}
