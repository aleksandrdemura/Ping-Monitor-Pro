// PingMonitorJava.java — Ping Monitor с графиками на Java

import java.io.*;
import java.util.*;
import java.util.regex.*;
import java.util.concurrent.*;

public class PingMonitorJava {
    private static final String HOST = "8.8.8.8";
    private static final int INTERVAL = 1;
    private static final int MAX_POINTS = 60;
    private static Deque<Double> pings = new ArrayDeque<>(MAX_POINTS);
    private static double minVal = 0, maxVal = 0, avgVal = 0, lossVal = 0;
    private static final Object lock = new Object();

    public static void main(String[] args) throws InterruptedException {
        System.out.println("Нажмите Ctrl+C для выхода.");
        ScheduledExecutorService exec = Executors.newSingleThreadScheduledExecutor();
        exec.scheduleAtFixedRate(() -> {
            double p = ping();
            synchronized (lock) {
                pings.addLast(p);
                if (pings.size() > MAX_POINTS) pings.removeFirst();
                updateStats();
            }
            drawGraph();
        }, 0, INTERVAL, TimeUnit.SECONDS);
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            exec.shutdown();
            System.out.println("\nВыход...");
        }));
        Thread.sleep(Long.MAX_VALUE);
    }

    private static double ping() {
        try {
            ProcessBuilder pb = new ProcessBuilder("ping", "-c", "1", HOST);
            Process p = pb.start();
            BufferedReader reader = new BufferedReader(new InputStreamReader(p.getInputStream()));
            String line;
            Pattern pattern = Pattern.compile("time[=<](\\d+\\.?\\d*)\\s*ms", Pattern.CASE_INSENSITIVE);
            while ((line = reader.readLine()) != null) {
                Matcher m = pattern.matcher(line);
                if (m.find()) {
                    return Double.parseDouble(m.group(1));
                }
            }
        } catch (Exception e) {}
        return -1;
    }

    private static void updateStats() {
        List<Double> vals = new ArrayList<>();
        for (double v : pings) if (v > 0) vals.add(v);
        if (!vals.isEmpty()) {
            minVal = Collections.min(vals);
            maxVal = Collections.max(vals);
            avgVal = vals.stream().mapToDouble(Double::doubleValue).average().orElse(0);
            lossVal = (1.0 - (double) vals.size() / pings.size()) * 100.0;
        } else {
            minVal = maxVal = avgVal = 0;
            lossVal = 0;
        }
    }

    private static void drawGraph() {
        System.out.print("\033[H\033[2J");
        System.out.flush();
        System.out.println("🌐 Ping Monitor Pro — Java Edition");
        System.out.printf("Хост: %s  |  Интервал: %dс%n", HOST, INTERVAL);
        System.out.printf("Статистика: мин=%.1fms  макс=%.1fms  сред=%.1fms  потерь=%.1f%%%n", minVal, maxVal, avgVal, lossVal);
        System.out.println("\nГрафик задержки (последние 60 сек):");
        if (pings.isEmpty()) return;
        double maxPing = Collections.max(pings);
        if (maxPing == 0) maxPing = 1;
        int height = 10;
        for (int level = height; level > 0; --level) {
            double threshold = maxPing * level / height;
            System.out.printf("%3.0fms ", threshold);
            int idx = 0;
            for (double v : pings) {
                if (idx++ >= 60) break;
                System.out.print(v >= threshold ? "█" : " ");
            }
            System.out.println();
        }
        System.out.print("     ");
        for (int i = 0; i < Math.min(60, pings.size()); ++i) System.out.print(i%10);
        System.out.println();
    }
}
