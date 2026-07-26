// pingmonitor_cpp.cpp — Ping Monitor с графиками на C++

#include <iostream>
#include <string>
#include <vector>
#include <deque>
#include <cstdlib>
#include <cstdio>
#include <thread>
#include <chrono>
#include <regex>
#include <mutex>
#include <algorithm>
#include <iomanip>

using namespace std;

const string HOST = "8.8.8.8";
const int INTERVAL = 1;
const int MAX_POINTS = 60;

mutex mtx;
deque<float> pings;
float min_val = 0, max_val = 0, avg_val = 0, loss_val = 0;

float ping_host() {
    string cmd = "ping -c 1 " + HOST + " | grep time=";
    FILE* pipe = popen(cmd.c_str(), "r");
    if (!pipe) return -1;
    char buffer[128];
    string result;
    while (fgets(buffer, sizeof(buffer), pipe) != nullptr) {
        result += buffer;
    }
    pclose(pipe);
    regex re(R"(time=(\d+\.?\d*)\s*ms)");
    smatch match;
    if (regex_search(result, match, re)) {
        return stof(match[1]);
    }
    return -1;
}

void update_stats() {
    lock_guard<mutex> lock(mtx);
    vector<float> vals;
    for (float p : pings) {
        if (p > 0) vals.push_back(p);
    }
    if (!vals.empty()) {
        min_val = *min_element(vals.begin(), vals.end());
        max_val = *max_element(vals.begin(), vals.end());
        avg_val = accumulate(vals.begin(), vals.end(), 0.0f) / vals.size();
        loss_val = (1.0f - (float)vals.size() / pings.size()) * 100.0f;
    } else {
        min_val = max_val = avg_val = 0;
        loss_val = 0;
    }
}

void draw_graph() {
    lock_guard<mutex> lock(mtx);
    cout << "\033[2J\033[H"; // clear screen
    cout << "🌐 Ping Monitor Pro — C++ Edition" << endl;
    cout << "Хост: " << HOST << "  |  Интервал: " << INTERVAL << "с" << endl;
    cout << "Статистика: мин=" << fixed << setprecision(1) << min_val << "ms  макс=" << max_val << "ms  сред=" << avg_val << "ms  потерь=" << loss_val << "%" << endl;
    cout << "\nГрафик задержки (последние 60 сек):" << endl;
    if (pings.empty()) return;
    float max_ping = *max_element(pings.begin(), pings.end());
    if (max_ping == 0) max_ping = 1;
    int height = 10;
    for (int level = height; level > 0; --level) {
        float threshold = max_ping * level / height;
        cout << setw(3) << (int)threshold << "ms ";
        for (size_t i = 0; i < min((size_t)60, pings.size()); ++i) {
            if (pings[i] >= threshold) cout << "█";
            else cout << " ";
        }
        cout << endl;
    }
    cout << "     ";
    for (int i = 0; i < min(60, (int)pings.size()); ++i) cout << i%10;
    cout << endl;
}

int main() {
    cout << "Нажмите Ctrl+C для выхода." << endl;
    auto last_time = chrono::steady_clock::now();
    while (true) {
        float p = ping_host();
        {
            lock_guard<mutex> lock(mtx);
            pings.push_back(p);
            if (pings.size() > MAX_POINTS) pings.pop_front();
        }
        update_stats();
        draw_graph();
        this_thread::sleep_until(last_time + chrono::seconds(INTERVAL));
        last_time += chrono::seconds(INTERVAL);
    }
    return 0;
}
