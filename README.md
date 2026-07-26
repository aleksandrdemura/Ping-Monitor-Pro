📊 Ping Monitor Pro — мониторинг пинга с графиками
Интерактивный инструмент для мониторинга задержки сети в реальном времени с визуализацией графиков, статистикой и экспортом данных.
Реализован на 7 языках программирования для демонстрации работы с сетевыми запросами и визуализацией.

https://img.shields.io/github/repo-size/yourname/pingmonitor
https://img.shields.io/github/stars/yourname/pingmonitor?style=social
https://img.shields.io/badge/License-MIT-blue.svg

🧠 Концепция
Ping Monitor Pro — это утилита для отслеживания задержки (ping) до указанного хоста в реальном времени. Она позволяет:

✅ Пинговать любой хост (по умолчанию 8.8.8.8) с заданным интервалом.

✅ Отображать график изменения задержки в реальном времени (последние 60 значений).

✅ Показывать статистику: минимальное, максимальное, среднее значение, потерю пакетов.

✅ Сохранять историю в CSV-файл для дальнейшего анализа.

✅ Работать в консоли с цветным выводом и ASCII-графиками (все версии).

✅ Поддерживать прерывание по Ctrl+C и корректное завершение.

🚀 Как запустить
Для каждой версии используются стандартные библиотеки или минимальные зависимости. Инструкции по установке и запуску:

Python
bash
pip install ping3  # опционально, если не хотим использовать системный ping
python pingmonitor_python.py
C++
bash
# Требуется компилятор с C++17 и стандартная библиотека
g++ -std=c++17 pingmonitor_cpp.cpp -o pingmonitor
./pingmonitor
Java
bash
javac PingMonitorJava.java && java PingMonitorJava
C# (.NET Core)
bash
dotnet run
Go
bash
go mod init pingmonitor
go run pingmonitor_go.go
Rust
bash
cargo new pingmonitor
cd pingmonitor
# Добавьте зависимости в Cargo.toml (см. код)
cargo run
JavaScript (Node.js)
bash
npm install
node pingmonitor_js.js
🧩 Пример интерфейса (консоль)
text
🌐 Ping Monitor Pro — Python Edition
Хост: 8.8.8.8  |  Интервал: 1с
Статистика: мин=12.3ms  макс=45.6ms  сред=23.4ms  потерь=0%

График задержки (последние 60 сек):
60ms █
50ms ██
40ms ███
30ms ██████
20ms ██████████
10ms ██████████████
 0ms ████████████████████
📦 Содержимое репозитория
Файл	Язык	Особенности
pingmonitor_python.py	Python	ping3 или subprocess, ASCII-график, цветной вывод
pingmonitor_cpp.cpp	C++	системный ping, ASCII-график, статистика
PingMonitorJava.java	Java	ProcessBuilder, ASCII-график, статистика
PingMonitorCSharp.cs	C#	Process, ASCII-график, статистика
pingmonitor_go.go	Go	exec.Command, ASCII-график, статистика
pingmonitor_rs.rs	Rust	Command, termion для цветов, ASCII-график
pingmonitor_js.js	JavaScript	child_process, ASCII-график, статистика
🔮 Расширенные функции
Экспорт в CSV — по нажатию клавиши e (в некоторых версиях).

Настройка интервала — можно передать параметр --interval (в некоторых версиях).

Сохранение логов — в файл ping.log.

📜 Лицензия
MIT — свободно используйте, модифицируйте и распространяйте.

🤝 Вклад
Приветствуются пул-реквесты с улучшениями, поддержкой новых платформ и расширением функциональности.

⭐ Если проект помогает вам мониторить сеть — поставьте звёздочку!
