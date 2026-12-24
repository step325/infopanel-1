// Cut verbatim from InfoPanel/Drawing/PanelDraw.cs (DrawTableSensorDisplay) with:
// sed -n '/private static void DrawTableSensorDisplay/,/private static void DrawMarqueeText/p' | head -n -1
using System;
using System.Data;
using InfoPanel.Models;
using InfoPanel.Plugins;

namespace InfoPanel.Drawing;

internal static partial class PanelDraw
{
        internal static void DrawTableSensorDisplay(SkiaGraphics g, TableSensorDisplayItem tableSensorDisplayItem, 
            int x, int y, float scale, string color, DataTable table)
        {
            var fontSize = (int)Math.Floor(tableSensorDisplayItem.FontSize * scale);
            var format = tableSensorDisplayItem.TableFormat;
            var maxRows = tableSensorDisplayItem.MaxRows;
            var formatParts = format.Split('|');
            var glowRadius = tableSensorDisplayItem.GlowEnabled ? tableSensorDisplayItem.GlowRadius : 0;
            var glowColor = tableSensorDisplayItem.GlowEnabled && !string.IsNullOrEmpty(tableSensorDisplayItem.GlowColor) ? tableSensorDisplayItem.GlowColor : null;
            var glowBlendMode = tableSensorDisplayItem.GlowEnabled ? tableSensorDisplayItem.GlowBlendMode : null;

            if (formatParts.Length == 0) return;

            (float fWidth, float fHeight) = g.MeasureString("A", tableSensorDisplayItem.Font, tableSensorDisplayItem.FontStyle, 
                fontSize, tableSensorDisplayItem.Bold, tableSensorDisplayItem.Italic, 
                tableSensorDisplayItem.Underline, tableSensorDisplayItem.Strikeout);

            var tWidth = 0;
            for (int i = 0; i < formatParts.Length; i++)
            {
                var split = formatParts[i].Split(':');
                if (split.Length == 2 && 
                    int.TryParse(split[0], out var column) && 
                    column < table.Columns.Count && 
                    int.TryParse(split[1], out var length))
                {
                    // Draw header if enabled
                    if (tableSensorDisplayItem.ShowHeader)
                    {
                        g.DrawString(table.Columns[column].ColumnName, 
                            tableSensorDisplayItem.Font, tableSensorDisplayItem.FontStyle, fontSize, color,
                            x + tWidth, y,
                            i != 0 && tableSensorDisplayItem.RightAlign, tableSensorDisplayItem.CenterAlign, 
                            tableSensorDisplayItem.Bold, tableSensorDisplayItem.Italic, 
                            tableSensorDisplayItem.Underline, tableSensorDisplayItem.Strikeout, 
                            tableSensorDisplayItem.Wrap, tableSensorDisplayItem.Ellipsis, length, 0, glowRadius, glowColor, glowBlendMode);
                    }

                    // Draw rows
                    var rows = Math.Min(table.Rows.Count, maxRows);
                    for (int j = 0; j < rows; j++)
                    {
                        if (table.Rows[j][column] is IPluginData pluginData)
                        {
                            g.DrawString(pluginData.ToString(), 
                                tableSensorDisplayItem.Font, tableSensorDisplayItem.FontStyle, fontSize, color,
                                x + tWidth, (int)(y + (fHeight * (j + (tableSensorDisplayItem.ShowHeader ? 1 : 0)))),
                                i != 0 && tableSensorDisplayItem.RightAlign, tableSensorDisplayItem.CenterAlign, 
                                tableSensorDisplayItem.Bold, tableSensorDisplayItem.Italic, 
                                tableSensorDisplayItem.Underline, tableSensorDisplayItem.Strikeout, 
                                tableSensorDisplayItem.Wrap, tableSensorDisplayItem.Ellipsis, length, 0, glowRadius, glowColor, glowBlendMode);
                        }
                    }

                    tWidth += length + 10;
                }
            }
        }

}
