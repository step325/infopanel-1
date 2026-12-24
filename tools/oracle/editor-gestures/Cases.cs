// The cases: hit tests of single items, clicks on lists, drags and arrow keys.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Windows.Input;
using InfoPanel;
using InfoPanel.Models;

internal static class Cases
{
    private static string F(double value) => value.ToString("R", CultureInfo.InvariantCulture);

    // kind x y width height rotation px py inside
    public static IEnumerable<string> Hits()
    {
        var random = new Random(1);
        int[] turns = { 0, 30, 45, 90, 180, -90, -135, 7 };
        for (var i = 0; i < 700; i++)
        {
            var guide = i % 7 == 0;
            var x = random.Next(-20, 120);
            var y = random.Next(-20, 120);
            var width = random.Next(1, 90);
            var height = random.Next(1, 60);
            var rotation = i % 3 == 0 ? random.Next(-180, 181) : turns[random.Next(turns.Length)];
            DisplayItem item = guide
                ? new GuideDisplayItem { X = x, Y = y, Length = width, Rotation = rotation }
                : new ShapeDisplayItem { X = x, Y = y, Width = width, Height = height, Rotation = rotation };
            var bounds = item.EvaluateBounds();
            for (var p = 0; p < 6; p++)
            {
                // Around the center, on half pixels, so that edges are hit too.
                var reach = (int)Math.Max(bounds.Width, bounds.Height) + 3;
                var px = Math.Floor(bounds.MidX) + random.Next(-reach, reach + 1) / 2.0;
                var py = Math.Floor(bounds.MidY) + random.Next(-reach, reach + 1) / 2.0;
                var inside = item.ContainsPoint(new System.Windows.Point(px, py));
                yield return $"{(guide ? "guide" : "shape")}\t{x}\t{y}\t{width}\t{height}\t{rotation}\t{F(px)}\t{F(py)}\t{(inside ? 1 : 0)}";
            }
        }
    }

    // Lists of 10x10 shapes that overlap.
    private static readonly (string Tree, string Turns)[] Lists =
    {
        ("a@0,0 b@5,5 c@8,0", ""),
        ("a@0,0 G[b@5,5 c@8,0] d@10,10", "c:45"),
        ("a@0,0 G~[b@5,5] H[c@8,0 d~@0,8] e!@12,4", "e:30"),
        ("a!@0,0 G![b@5,5 c@20,0] d~@3,3", "a:90"),
        ("G[] a@0,0 H[b@0,0 c@4,4]", "b:-45"),
    };

    // tree rotations preselection button add drag px py => dump outcome
    public static IEnumerable<string> Clicks()
    {
        var random = new Random(2);
        foreach (var (tree, turns) in Lists)
        {
            var names = Trees.Flatten(Trees.Parse(tree)).Select(item => item.Name).ToList();
            var selections = new[] { "-" }.Concat(names).Append(string.Join(",", names.Take(2))).ToList();
            foreach (var selection in selections)
                for (var i = 0; i < 24; i++)
                {
                    var (px, py) = (random.Next(-6, 60) / 2.0, random.Next(-6, 60) / 2.0);
                    var button = i % 2 == 0 ? MouseButton.Left : MouseButton.Middle;
                    var (add, drag) = (i % 4 == 3, i % 6 != 4);
                    var scene = new Scene(tree, selection, turns, 5, drag);
                    scene.Press(px, py, button, add);
                    var outcome = scene.Window.WindowMoves > 0 ? "window" : scene.Window.Dragging ? "drag" : "none";
                    yield return $"{tree}\t{turns}\t{selection}\t{(button == MouseButton.Left ? "left" : "middle")}\t{(add ? 1 : 0)}\t{(drag ? 1 : 0)}\t{F(px)}\t{F(py)}\t{scene.Dump()}\t{outcome}";
                }
        }
    }

    // No groups: entering and leaving them is in the drags of the editing oracle.
    private static readonly (string Tree, string Turns)[] Boards =
    {
        ("a@7,3 b@43,28 c!@60,60 d~@20,20", ""),
        ("v:guide@50,0 h:guide@0,30 a@3,4 b@61,45", "v:90"),
        ("s:guide@20,20 a@-13,-7 b@17,9 t:guide@0,0", "s:30;t:-45;b:15"),
        ("h:guide@0,25 i:guide@0,31 a@0,0 b@12,40 g~:guide@0,12", "a:45"),
    };

    // tree rotations selection step pressx pressy moves(x,y,shift;...) => dumps(|)
    public static IEnumerable<string> Moves()
    {
        var random = new Random(3);
        int[] steps = { 1, 5, 10, 20 };
        for (var i = 0; i < 400; i++)
        {
            var (tree, turns) = Boards[i % Boards.Length];
            var items = Trees.Parse(tree);
            var plain = items.Where(item => item is not GuideDisplayItem && !item.Hidden).ToList();
            var picked = plain.OrderBy(_ => random.Next()).Take(1 + random.Next(plain.Count)).Select(item => item.Name).ToList();
            // A guide is dragged too, now and then, and the items snap to where it went.
            if (i % 5 == 0) picked.AddRange(items.OfType<GuideDisplayItem>().Where(g => !g.Hidden).Take(1).Select(g => g.Name));
            var selection = string.Join(",", picked);
            var step = steps[random.Next(steps.Length)];
            var first = items.First(item => item.Name == picked[0]);
            // Inside the first picked item, turned or not: its center.
            var bounds = first.EvaluateBounds();
            var (sx, sy) = (bounds.MidX + random.Next(-2, 3) / 4.0, bounds.MidY + random.Next(-2, 3) / 4.0);
            var scene = new Scene(tree, selection, turns, step);
            scene.Press(sx, sy, MouseButton.Left);
            var moves = new List<string>();
            var dumps = new List<string>();
            var shift = false;
            for (var m = 0; m < 6; m++)
            {
                if (random.Next(3) == 0) shift = !shift;
                var reach = m < 2 ? 6 : 90;
                var (px, py) = (sx + random.Next(-reach * 4, reach * 4 + 1) / 4.0, sy + random.Next(-reach * 4, reach * 4 + 1) / 4.0);
                scene.Move(px, py, shift);
                moves.Add($"{F(px)},{F(py)},{(shift ? 1 : 0)}");
                dumps.Add(scene.Dump());
            }
            scene.Window.Release();
            dumps.Add(scene.Dump());
            yield return $"{tree}\t{turns}\t{selection}\t{step}\t{F(sx)}\t{F(sy)}\t{string.Join(";", moves)}\t{string.Join("|", dumps)}";
        }
    }

    // Arrows let go while a drag is under way, between movements, then the button
    // released. The press is at 5,5; an event is a movement `x,y` or an arrow.
    // tree selection step events(;) => dumps after each event and after release(|)
    public static IEnumerable<string> Interrupted()
    {
        var cases = new (string Tree, string Selection, int Step, string Events)[]
        {
            ("a@0,0 G[b@40,0]", "a", 5, "45,5;Down"),
            ("a@0,0 G[b@40,0]", "a", 5, "45,5;Left"),
            ("G[b@40,0] a@0,0", "a", 1, "45,5;Up"),
            ("G[a@0,0 b@40,0]", "a", 5, "5,45;Right"),
            ("G[a@0,0 b@40,0] c@80,0", "a,c", 5, "5,45;Down"),
            ("a@0,0 G[b@40,0] H[c@80,0]", "a", 5, "85,5;Down"),
            ("a@0,0 G[b@20,0]", "a", 20, "Right"),
            ("a@0,0 G[b@20,0]", "a", 5, "Right;Right;Right"),
            ("a@0,0 G[b@40,0]", "a", 20, "45,5;Down"),
            ("a@0,0 G[b@40,0]", "a", 20, "25,5;Right"),
            ("a@0,0 G[b@40,0]", "a", 5, "45,5;Down;85,85"),
            ("a@0,0 G[b@40,0]", "a", 5, "45,5;Down;65,5"),
            // Back where it started: the group of the last movement still takes it.
            ("a@0,0 G[b@40,0]", "a", 20, "45,5;Left;Left"),
            // A movement that moves nothing still looks for a group.
            ("a@0,0 G[b@5,0]", "a", 5, "5,5"),
        };
        foreach (var (tree, selection, step, events) in cases)
        {
            var scene = new Scene(tree, selection, "", step);
            scene.Press(5, 5, MouseButton.Left);
            var dumps = new List<string>();
            foreach (var one in events.Split(';'))
            {
                var at = one.Split(',');
                if (at.Length == 2)
                    scene.Move(double.Parse(at[0], CultureInfo.InvariantCulture), double.Parse(at[1], CultureInfo.InvariantCulture), false);
                else
                    scene.Window.KeyUp(Enum.Parse<Key>(one));
                dumps.Add(scene.Dump());
            }
            scene.Window.Release();
            dumps.Add(scene.Dump());
            yield return $"{tree}\t{selection}\t{step}\t{events}\t{string.Join("|", dumps)}";
        }
    }

    // No locked item: the original moves them, the crate does not.
    public static IEnumerable<string> Keys()
    {
        const string tree = "a@7,3 G[b@10,0 c~@20,0] d~@5,5 e@-3,8";
        foreach (var selection in new[] { "-", "a", "b", "c", "d", "G", "a,e", "G,a", "d,e" })
            foreach (var step in new[] { 1, 5, 20 })
                foreach (var key in new[] { Key.Up, Key.Down, Key.Left, Key.Right, Key.Delete })
                {
                    var scene = new Scene(tree, selection, "", step);
                    scene.Window.KeyUp(key);
                    yield return $"{tree}\t{selection}\t{step}\t{key}\t{scene.Dump()}";
                }
    }
}
