# pingmonitor_python.py — Ping Monitor с графиками на Python

import subprocess
import time
import sys
import threading
from collections import deque
import re

HOST = "8.8.8.8"
INTERVAL = 1  # секунды
MAX_POINTS = 60

class PingMonitor:
    def __init__(self):
        self.pings = deque(maxlen=MAX_POINTS)
        self.lock = threading.Lock()
        self.running = True
        self.stats = {"min": float('inf'), "max": 0, "avg": 0, "loss": 0}

    def ping(self):
        try:
            # Используем системный ping
            if sys.platform.startswith('win'):
                cmd = ['ping', '-n', '1', HOST]
            else:
                cmd = ['ping', '-c', '1', HOST]
            output = subprocess.check_output(cmd, stderr=subprocess.STDOUT).decode()
            # Парсим время
            match = re.search(r'time[=<](\d+\.?\d*)\s*ms', output, re.I)
            if match:
                return float(match.group(1))
            else:
                return None
        except:
            return None

    def update_stats(self):
        with self.lock:
            vals = [p for p in self.pings if p is not None]
            if vals:
                self.stats['min'] = min(vals)
                self.stats['max'] = max(vals)
                self.stats['avg'] = sum(vals) / len(vals)
                self.stats['loss'] = (len(self.pings) - len(vals)) / len(self.pings) * 100
            else:
                self.stats = {"min": 0, "max": 0, "avg": 0, "loss": 0}

    def draw_graph(self):
        with self.lock:
            vals = [p if p is not None else 0 for p in self.pings]
            if not vals:
                return
            max_val = max(vals) if max(vals) > 0 else 1
            height = 10
            # Строим гистограмму
            print("\033[H\033[J")  # clear screen
            print(f"🌐 Ping Monitor Pro — Python Edition")
            print(f"Хост: {HOST}  |  Интервал: {INTERVAL}с")
            print(f"Статистика: мин={self.stats['min']:.1f}ms  макс={self.stats['max']:.1f}ms  сред={self.stats['avg']:.1f}ms  потерь={self.stats['loss']:.1f}%")
            print("\nГрафик задержки (последние 60 сек):")
            # Горизонтальная гистограмма (по вертикали)
            for level in range(height, 0, -1):
                threshold = max_val * level / height
                line = ""
                for val in vals[-60:]:
                    if val >= threshold:
                        line += "█"
                    else:
                        line += " "
                print(f"{int(threshold):3d}ms {line}")
            # Ось X
            print("     " + "".join([str(i%10) for i in range(min(60, len(vals)))]))

    def run(self):
        print("Нажмите Ctrl+C для выхода.")
        last_update = time.time()
        while self.running:
            ping_val = self.ping()
            with self.lock:
                self.pings.append(ping_val)
            self.update_stats()
            self.draw_graph()
            time.sleep(INTERVAL - (time.time() - last_update))
            last_update = time.time()

    def stop(self):
        self.running = False

if __name__ == "__main__":
    monitor = PingMonitor()
    try:
        monitor.run()
    except KeyboardInterrupt:
        monitor.stop()
        print("\nВыход...")
