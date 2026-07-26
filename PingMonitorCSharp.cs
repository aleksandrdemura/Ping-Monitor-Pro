// PingMonitorCSharp.cs — Ping Monitor с графиками на C#

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;

class PingMonitorCSharp
{
    private const string HOST = "8.8.8.8";
    private const int INTERVAL = 1;
    private const int MAX_POINTS = 60;
    private static Queue<double> pings = new Queue<double>(MAX_POINTS);
    private static double minVal, maxVal, avgVal, lossVal;
    private static readonly object lockObj = new object();

    static void Main()
    {
        Console.WriteLine("Нажмите Ctrl+C для выхода.");
        Timer timer = new Timer(_ => {
            double p = Ping();
            lock (lockObj)
            {
                pings.Enqueue(p);
                if (pings.Count > MAX_POINTS) pings.Dequeue();
                UpdateStats();
            }
            DrawGraph();
        }, null, 0, INTERVAL * 1000);

        Console.CancelKeyPress += (sender, e) => {
            e.Cancel = true;
            timer.Dispose();
            Console.WriteLine("\nВыход...");
        };

        Thread.Sleep(Timeout.Infinite);
    }

    private static double Ping()
    {
        try
        {
            Process process = new Process();
            process.StartInfo.FileName = "ping";
            process.StartInfo.Arguments = $"-c 1 {HOST}";
            process.StartInfo.UseShellExecute = false;
            process.StartInfo.RedirectStandardOutput = true;
            process.Start();
            string output = process.StandardOutput.ReadToEnd();
            process.WaitForExit();
            Match m = Regex.Match(output, @"time[=<](\d+\.?\d*)\s*ms", RegexOptions.IgnoreCase);
            if (m.Success) return double.Parse(m.Groups[1].Value);
        }
        catch { }
        return -1;
    }

    private static void UpdateStats()
    {
        var vals = pings.Where(p => p > 0).ToList();
        if (vals.Any())
        {
            minVal = vals.Min();
            maxVal = vals.Max();
            avgVal = vals.Average();
            lossVal = (1.0 - (double)vals.Count / pings.Count) * 100.0;
        }
        else
        {
            minVal = maxVal = avgVal = 0;
            lossVal = 0;
        }
    }

    private static void DrawGraph()
    {
        Console.Clear();
        Console.WriteLine("🌐 Ping Monitor Pro — C# Edition");
        Console.WriteLine($"Хост: {HOST}  |  Интервал: {INTERVAL}с");
        Console.WriteLine($"Статистика: мин={minVal:F1}ms  макс={maxVal:F1}ms  сред={avgVal:F1}ms  потерь={lossVal:F1}%");
        Console.WriteLine("\nГрафик задержки (последние 60 сек):");
        if (pings.Count == 0) return;
        double maxPing = pings.Max();
        if (maxPing == 0) maxPing = 1;
        int height = 10;
        for (int level = height; level > 0; --level)
        {
            double threshold = maxPing * level / height;
            Console.Write($"{threshold,3:F0}ms ");
            int i = 0;
            foreach (var v in pings)
            {
                if (++i > 60) break;
                Console.Write(v >= threshold ? "█" : " ");
            }
            Console.WriteLine();
        }
        Console.Write("     ");
        for (int i = 0; i < Math.Min(60, pings.Count); ++i) Console.Write(i % 10);
        Console.WriteLine();
    }
}
