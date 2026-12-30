package com.ricemath.agn;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library at the same time and get the results of one thread. */
public final class ThreadsTest {
    private ThreadsTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double want = Agn.eddington_ratio(1e45, 1e8);
        Uncertain wantU = Agn.eddington_ratio_u(new Measured(1e45, 1e44), new Measured(1e8, 1e7), null);
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                Settings own = new Settings();
                for (int i = 0; i < 500; i++) {
                    if (Agn.eddington_ratio(1e45, 1e8) != want || Agn.eddington_ratio(1e45, 1e8, own) != want
                            || !Agn.eddington_ratio_u(new Measured(1e45, 1e44), new Measured(1e8, 1e7), null)
                                    .equals(wantU)) {
                        bad.incrementAndGet();
                    }
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        Check.ok(bad.get() == 0, bad.get() + " calls gave another result");
        Check.finish("ThreadsTest");
    }
}
