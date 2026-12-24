// A list of items on an overlay window, and the events of a case.
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Windows.Input;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.Views.Common;

internal sealed class Scene
{
    public readonly DisplayWindow Window;

    // `rotations` is `name:degrees;...`.
    public Scene(string tree, string selection, string rotations, int step = 5, bool drag = true)
    {
        SharedModel.Instance = new SharedModel { DisplayItems = Trees.Parse(tree) };
        foreach (var turn in rotations.Split(';', System.StringSplitOptions.RemoveEmptyEntries))
        {
            var parts = turn.Split(':');
            Trees.Flatten(SharedModel.Instance.DisplayItems).First(item => item.Name == parts[0]).Rotation =
                int.Parse(parts[1], CultureInfo.InvariantCulture);
        }
        Trees.Select(SharedModel.Instance.DisplayItems, selection.Split(','));
        SharedModel.Instance.MoveValue = step;
        SharedModel.Instance.SelectedProfile.Drag = drag;
        Keyboard.Down.Clear();
        Window = new DisplayWindow { Profile = SharedModel.Instance.SelectedProfile };
    }

    public string Dump() => Trees.Dump(SharedModel.Instance.DisplayItems);

    public void Press(double x, double y, MouseButton button, bool add = false)
    {
        Keyboard.Down.Clear();
        if (add) Keyboard.Down.Add(Key.LeftCtrl);
        Window.Press(new MouseButtonEventArgs { At = new System.Windows.Point(x, y), ChangedButton = button });
    }

    public void Move(double x, double y, bool shift)
    {
        Keyboard.Down.Clear();
        if (shift) Keyboard.Down.Add(Key.LeftShift);
        Window.Move(new MouseEventArgs { At = new System.Windows.Point(x, y) });
    }
}
