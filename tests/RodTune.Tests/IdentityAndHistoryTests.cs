using System.Diagnostics;
using System.Text;
using RodTune.Core.Identity;
using Xunit;

namespace RodTune.Tests;

public class IdentityAndHistoryTests
{
    [Fact]
    public void NameResolverPrefersDiscordThenWindowsDisplayThenUsernameThenPc()
    {
        var discord = NameResolver.Resolve("Ethan Discord", "Ethan Windows", "ethan", "GAME-PC");
        Assert.Equal("Ethan Discord", discord.Name);
        Assert.Equal(NameResolver.DiscordSource, discord.Source);

        var windows = NameResolver.Resolve("  ", "Ethan Windows", "ethan", "GAME-PC");
        Assert.Equal("Ethan Windows", windows.Name);
        Assert.Equal(NameResolver.WindowsSource, windows.Source);

        var username = NameResolver.Resolve(null, "", "ethan", "GAME-PC");
        Assert.Equal("ethan", username.Name);
        Assert.Equal(NameResolver.WindowsSource, username.Source);

        var pc = NameResolver.Resolve(null, null, " ", "GAME-PC");
        Assert.Equal("GAME-PC", pc.Name);
        Assert.Equal(NameResolver.PcSource, pc.Source);
    }

    [Fact]
    public void DiscordReadyPrefersGlobalNameThenUsername()
    {
        var withGlobal = """{"cmd":"DISPATCH","evt":"READY","data":{"user":{"username":"erod","global_name":"Erod"}}}""";
        Assert.Equal("Erod", DiscordIpc.NameFromReadyJson(withGlobal));
        Assert.Equal("42", DiscordIpc.UserIdFromReadyJson("""{"cmd":"DISPATCH","evt":"READY","data":{"user":{"id":"42","username":"erod"}}}"""));

        var usernameOnly = """{"cmd":"DISPATCH","evt":"READY","data":{"user":{"username":"erod","global_name":null}}}""";
        Assert.Equal("erod", DiscordIpc.NameFromReadyJson(usernameOnly));
    }

    [Fact]
    public async Task DiscordHandshakeTimesOutAndFailsSilently()
    {
        await using var stream = new HangStream();
        using var timeout = new CancellationTokenSource(TimeSpan.FromMilliseconds(250));
        var clock = Stopwatch.StartNew();
        var name = await DiscordIpc.HandshakeAndReadNameAsync(stream, "123456789012345678", timeout.Token);
        clock.Stop();

        Assert.Null(name);
        Assert.True(clock.Elapsed < TimeSpan.FromSeconds(2));
    }

    [Fact]
    public async Task DiscordHandshakeReadsReadyName()
    {
        var ready = DiscordIpc.EncodeFrame(1, """{"cmd":"DISPATCH","evt":"READY","data":{"user":{"username":"erod","global_name":"Erod"}}}""");
        await using var stream = new ReplyStream(ready);

        var name = await DiscordIpc.HandshakeAndReadNameAsync(stream, "123456789012345678", CancellationToken.None);
        Assert.Equal("Erod", name);
    }

    [Fact]
    public void HistoryKeyPersistsAndSurvivesBesideBackups()
    {
        var root = Path.Combine(Path.GetTempPath(), "RodTuneHistoryTests", Guid.NewGuid().ToString("N"));
        var store = new HistoryStore(root);
        var first = store.GetOrCreateKey();
        var second = store.GetOrCreateKey();

        Assert.True(HistoryKey.IsValid(first));
        Assert.Equal(first, second);
        Assert.True(File.Exists(store.KeyPath));

        store.SaveName("Ethan");
        Assert.Equal("Ethan", store.LoadSavedName());

        Directory.CreateDirectory(Path.Combine(root, "backups"));
        Directory.Delete(Path.Combine(root, "backups"), true);
        Assert.Equal(first, new HistoryStore(root).GetOrCreateKey());
        Assert.Equal("Ethan", new HistoryStore(root).LoadSavedName());
    }

    [Fact]
    public void PlaceholderDiscordClientIdIsRejected()
    {
        Assert.False(DiscordIpc.IsUsableClientId("YOUR_DISCORD_APPLICATION_CLIENT_ID"));
        Assert.False(DiscordIpc.IsUsableClientId(""));
        Assert.True(DiscordIpc.IsUsableClientId("123456789012345678"));
        Assert.True(DiscordIpc.IsUsableClientId("1585326949662859286"));
    }

    private sealed class ReplyStream : Stream
    {
        private readonly MemoryStream _incoming;

        public ReplyStream(byte[] reply)
        {
            _incoming = new MemoryStream(reply);
        }

        public override bool CanRead => true;
        public override bool CanSeek => false;
        public override bool CanWrite => true;
        public override long Length => _incoming.Length;
        public override long Position { get => _incoming.Position; set => _incoming.Position = value; }
        public override void Flush() { }
        public override int Read(byte[] buffer, int offset, int count) => _incoming.Read(buffer, offset, count);
        public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
        public override void SetLength(long value) => throw new NotSupportedException();
        public override void Write(byte[] buffer, int offset, int count) { }
        protected override void Dispose(bool disposing)
        {
            if (disposing) _incoming.Dispose();
            base.Dispose(disposing);
        }
    }

    private sealed class HangStream : Stream
    {
        public override bool CanRead => true;
        public override bool CanSeek => false;
        public override bool CanWrite => true;
        public override long Length => 0;
        public override long Position { get; set; }

        public override void Flush()
        {
        }

        public override int Read(byte[] buffer, int offset, int count) => throw new NotSupportedException();

        public override async Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
        {
            await Task.Delay(Timeout.Infinite, cancellationToken);
            return 0;
        }

        public override ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
        {
            return new ValueTask<int>(WaitForever(cancellationToken));
        }

        public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
        public override void SetLength(long value) => throw new NotSupportedException();
        public override void Write(byte[] buffer, int offset, int count)
        {
        }

        public override Task WriteAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) => Task.CompletedTask;

        public override ValueTask WriteAsync(ReadOnlyMemory<byte> buffer, CancellationToken cancellationToken = default) => ValueTask.CompletedTask;

        private static async Task<int> WaitForever(CancellationToken cancellationToken)
        {
            await Task.Delay(Timeout.Infinite, cancellationToken);
            return 0;
        }
    }
}
