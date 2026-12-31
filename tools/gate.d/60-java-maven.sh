# Package and replay the Java binding from a jar without a native library override.
python3 -I tools/check_java_maven.py --self-test
python3 -I tools/check_java_maven.py
python3 -I tools/java_jar_gate.py
