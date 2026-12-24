// Stand-ins for what the copied handlers call: the keyboard, the window, the dispatcher,
// the monitors and the window manager. Calls through the dispatcher run at once.
using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using InfoPanel.Models;

namespace System.Windows
{
    public class Dispatcher
    {
        public Task InvokeAsync(Action action) { action(); return Task.CompletedTask; }
        public void BeginInvoke(Action action) => action();
        public void Invoke(Action action) => action();
    }

    public class Application
    {
        public static Application Current = new InfoPanel.App();
        public Dispatcher Dispatcher = new Dispatcher();
    }

    public struct Rect { public double Left; public double Top; public double Width; public double Height; }
}

namespace System.Windows.Input
{
    public enum Key { Delete, Up, Down, Left, Right, LeftShift, RightShift, LeftCtrl }

    public enum MouseButton { Left, Middle, Right }

    public static class Keyboard
    {
        public static readonly HashSet<Key> Down = new();
        public static bool IsKeyDown(Key key) => Down.Contains(key);
    }

    public class KeyEventArgs { public Key Key; }

    public class MouseEventArgs { public System.Windows.Point At; }

    public class MouseButtonEventArgs : MouseEventArgs { public MouseButton ChangedButton; }
}

namespace InfoPanel
{
    public class App : System.Windows.Application
    {
        public void ShowDisplayWindow(Profile profile) => DisplayWindowManager.Instance.Open.Add(profile.Guid);
        public void CloseDisplayWindow(Profile profile) => DisplayWindowManager.Instance.Open.Remove(profile.Guid);
    }

    public class DisplayWindowManager
    {
        public static DisplayWindowManager Instance = new();
        public HashSet<Guid> Open = new();
        public bool IsWindowOpen(Guid guid) => Open.Contains(guid);
    }

    public class Logging
    {
        public void Debug(params object[] values) { }
    }
}

namespace InfoPanel.Models
{
    public partial class Profile
    {
        public string Name { get; set; } = "Profile";
        public bool Active { get; set; } = true;
        public bool Drag { get; set; } = true;
        public string TriggerProcessNames { get; set; }
        public int WindowX { get; set; }
        public int WindowY { get; set; }
        public TargetWindow TargetWindow { get; set; }
    }

    public record TargetWindow(int X, int Y, int Width, int Height, string DeviceName);
}

namespace InfoPanel.Views.Common
{
    public class MonitorInfo { public System.Windows.Rect Bounds; public string DeviceName; }

    public static class ScreenHelper
    {
        public static MonitorInfo GetWindowScreen(object window) => null;
        public static System.Windows.Point GetWindowPositionPhysical(object window) => default;
        public static System.Windows.Point GetWindowRelativePosition(MonitorInfo screen, System.Windows.Point position) => default;
    }

    public partial class DisplayWindow
    {
        private static readonly Logging Logger = new();
        public Profile Profile;
        public int WindowMoves;
        private bool _dragMove;

        // The pointer is already in pixels of the profile.
        private static System.Windows.Point GetProfilePoint(System.Windows.Input.MouseEventArgs e) => e.At;

        private void DragMove() => WindowMoves++;

        public void Press(System.Windows.Input.MouseButtonEventArgs e) => Window_MouseDown(this, e);
        public void Move(System.Windows.Input.MouseEventArgs e) => Window_MouseMove(this, e);
        public void Release() => Window_MouseUp(this, null);
        public void KeyUp(System.Windows.Input.Key key) => Window_KeyUp(this, new System.Windows.Input.KeyEventArgs { Key = key });
        public bool Dragging => dragStart;
    }
}

namespace InfoPanel.Services
{
    public sealed partial class ForegroundAppMonitor
    {
        private static readonly Logging Logger = new();

        public static List<Profile> Matching(List<Profile> profiles, string foreground) =>
            GetMatchingTriggerProfiles(profiles, foreground);

        public static void Apply(List<Profile> profiles, List<Profile> matching, bool hideOthers) =>
            ApplyVisibility(profiles, matching, hideOthers, default);
    }
}

namespace InfoPanel
{
    // ReconcileVisibilityToActiveOnly reads the list of the program.
    public class ConfigModel
    {
        public static ConfigModel Instance = new();
        public List<Profile> Profiles = new();
        public List<Profile> GetProfilesCopy() => Profiles;
    }
}

namespace InfoPanel
{
    public partial class SharedModel
    {
        // An observable field of the program, with its default.
        public int MoveValue = 5;
    }
}
