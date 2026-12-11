# 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
FROM python:3.12-slim
RUN pip install --no-cache-dir websockets==16.0 zstandard==0.25.0
COPY recorder.py /app/recorder.py
CMD ["python", "-u", "/app/recorder.py"]
