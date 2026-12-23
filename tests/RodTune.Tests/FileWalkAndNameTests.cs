using Xunit;

using RodTune.Core.Safety;

namespace RodTune.Tests;

public class FileWalkAndNameTests
{
    [Fact]
    public void SafeFileWalkListsNestedFiles()
    {
        var root = Path.Combine(Path.GetTempPath(), "rodtune-walk-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(Path.Combine(root, "a", "b"));
        File.WriteAllText(Path.Combine(root, "one"), "1");
        File.WriteAllText(Path.Combine(root, "a", "two"), "2");
        File.WriteAllText(Path.Combine(root, "a", "b", "three"), "3");
        try
        {
            var files = SafeFileWalk.EnumerateFiles(root).Select(Path.GetFileName).OrderBy(x => x).ToList();
            Assert.Equal(new[] { "one", "three", "two" }, files);
        }
        finally
        {
            Directory.Delete(root, true);
        }
    }

    [Fact]
    public void SafeFileWalkReturnsEmptyForMissingFolder()
    {
        Assert.Empty(SafeFileWalk.EnumerateFiles(Path.Combine(Path.GetTempPath(), "rodtune-missing-" + Guid.NewGuid().ToString("N"))));
    }

}
