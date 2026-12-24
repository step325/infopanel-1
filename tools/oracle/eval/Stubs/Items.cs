// Stand-ins for the bases of the display items and for the settings.
using System;
using CommunityToolkit.Mvvm.ComponentModel;
using SkiaSharp;

namespace InfoPanel.Models
{
    public class Profile { public float FontScale => 1.33f; }

    public abstract class DisplayItem : ObservableObject
    {
        public Profile Profile { get; set; } = new();
        public Guid Guid { get; set; } = Guid.NewGuid();
        public string Name { get; set; } = "DisplayItem";
        public int X { get; set; }
        public int Y { get; set; }
        public int Rotation { get; set; }
        protected DisplayItem() { }
        protected DisplayItem(string name, Profile profile) { Name = name; Profile = profile; }
        public virtual void SetProfile(Profile profile) => Profile = profile;
        public abstract string EvaluateText();
        public abstract string EvaluateColor();
        public abstract (string, string) EvaluateTextAndColor();
        public abstract SKSize EvaluateSize();
        public abstract SKRect EvaluateBounds();
        public abstract object Clone();
    }

    public class ImageDisplayItem : DisplayItem
    {
        public int Scale { get; set; } = 100;
        public bool PersistentCache { get; set; }
        public ImageDisplayItem() { }
        public ImageDisplayItem(string name, Profile profile) : base(name, profile) { }
        public override string EvaluateText() => Name;
        public override string EvaluateColor() => "#000000";
        public override (string, string) EvaluateTextAndColor() => (Name, "#000000");
        public override SKSize EvaluateSize() => new(0, 0);
        public override SKRect EvaluateBounds() => new(0, 0, 0, 0);
        public override object Clone() => MemberwiseClone();
    }

    /// <summary>The clock the original code reads, set by the cases.</summary>
    public readonly struct DateTime(System.DateTime value)
    {
        private readonly System.DateTime _value = value;
        public static System.DateTime Current;
        public static DateTime Now => new(Current);
        public static DateTime UtcNow => new(Current);
        public static DateTime Today => new(Current.Date);
        public static DateTime MinValue => new(System.DateTime.MinValue);
        public static bool operator ==(DateTime a, DateTime b) => a._value == b._value;
        public static bool operator !=(DateTime a, DateTime b) => a._value != b._value;
        public static TimeSpan operator -(DateTime a, DateTime b) => a._value - b._value;
        public override bool Equals(object? other) => other is DateTime d && d._value == _value;
        public override int GetHashCode() => _value.GetHashCode();
        public string ToString(string format) => _value.ToString(format);
    }

    public class Settings
    {
        public int TargetGraphUpdateRate = -1;
        public int TargetFrameRate = 15;
    }

    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        public Settings Settings { get; } = new();
    }
}
