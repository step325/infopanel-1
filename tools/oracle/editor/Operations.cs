// Runs the copied functions on the scenarios.
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Data;
using InfoPanel;
using InfoPanel.Models;

namespace InfoPanel
{
    internal partial class Buttons
    {
        private bool _isHandlingSelection;
        private static DisplayItem SelectedItem => SharedModel.Instance.SelectedItem;
        private void ScrollToView(DisplayItem item) { }

        public void Run(string operation)
        {
            var none = new RoutedEventArgs();
            switch (operation)
            {
                case "up": ButtonPushUp_Click(null, none); break;
                case "down": ButtonPushDown_Click(null, none); break;
                case "top": ButtonPushBack_Click(null, none); break;
                case "end": ButtonPushFront_Click(null, none); break;
                case "delete": ButtonDelete_Click(null, none); break;
                case "duplicate": SharedModel.Instance.DuplicateSelectedItems(); break;
                case "add":
                    var added = (ShapeDisplayItem)Trees.Parse("N").Single();
                    SharedModel.Instance.AddDisplayItem(added);
                    break;
                case "group": ButtonGroup_Click(null, none); break;
            }
        }
    }

    internal partial class DragOracle
    {
        public Profile Profile => SharedModel.Instance.SelectedProfile;

        // Window_MouseMove moves the selected items that are not locked, then these.
        public void Run(int dx, int dy)
        {
            foreach (var item in SharedModel.Instance.SelectedVisibleItems)
            {
                if (item.IsLocked) continue;
                item.X += dx;
                item.Y += dy;
            }
            UpdateDragHoverGroup();
            ApplyDragGroupTarget();
        }
    }

    internal partial class ListOracle
    {
        private string _searchText;

        public IEnumerable<DisplayItem> Visible(IEnumerable<DisplayItem> items, string query)
        {
            _searchText = query;
            return items.Where(item =>
            {
                var args = new FilterEventArgs { Item = item };
                DisplayItemsViewSource_Filter(null, args);
                return args.Accepted;
            }).ToList();
        }
    }

    internal partial class ReplaceOracle
    {
        public void Run(SensorTreeItem sensor, DisplayItem item)
        {
            switch (sensor)
            {
                case HwInfoSensorItem hwInfo: ReplaceHwInfoSensor(hwInfo, item); break;
                case LibreSensorItem libre: ReplaceLibreSensor(libre, item); break;
                case PluginSensorItem plugin: ReplacePluginSensor(plugin, item); break;
            }
        }
    }
}
