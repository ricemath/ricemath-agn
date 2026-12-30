package com.ricemath.agn;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** The functions that take arrays or give records. Each has the name of the C function. */
public final class AgnArrays {
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;

    private AgnArrays() {
    }

    /**
     * The velocities of a line profile, all in km/s.
     *
     * @param v05KmS the velocity below which 5 per cent of the flux lies
     * @param v10KmS 10 per cent
     * @param v50KmS 50 per cent
     * @param v90KmS 90 per cent
     * @param v95KmS 95 per cent
     * @param w80KmS v90 - v10
     * @param w90KmS v95 - v05
     * @param offsetKmS (v05 + v95) / 2
     * @param asymmetry the asymmetry of the wings
     */
    public record LineVelocities(double v05KmS, double v10KmS, double v50KmS, double v90KmS, double v95KmS,
            double w80KmS, double w90KmS, double offsetKmS, double asymmetry) {
    }

    /**
     * A Gaussian component of a line.
     *
     * @param flux the integrated flux (above 0)
     * @param velocityKmS the centre in km/s
     * @param sigmaKmS the standard deviation in km/s (above 0)
     */
    public record GaussianComponent(double flux, double velocityKmS, double sigmaKmS) {
    }

    /**
     * The parameters of the magnitude form of a luminosity function.
     *
     * @param phiStarPerMag the normalisation for each magnitude
     * @param alpha the first slope
     * @param beta the second slope
     */
    public record MagParameters(double phiStarPerMag, double alpha, double beta) {
    }

    private static LineVelocities velocities(MemorySegment s) {
        return new LineVelocities(s.get(D, 0), s.get(D, 8), s.get(D, 16), s.get(D, 24), s.get(D, 32), s.get(D, 40),
                s.get(D, 48), s.get(D, 56), s.get(D, 64));
    }

    private static Native.Args array(Native.Args args, double[] values) {
        args.doubles(values);
        return args.add(ValueLayout.JAVA_LONG, (long) values.length);
    }

    /**
     * The velocities of a sampled line profile.
     *
     * @param velocityKmS the velocity of each sample in km/s, increasing
     * @param flux the flux of each sample
     * @return the velocities
     */
    public static LineVelocities profile_velocities(double[] velocityKmS, double[] flux) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            array(array(args, velocityKmS), flux);
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(9, D));
            args.call("profile_velocities");
            return velocities(out);
        }
    }

    /**
     * The velocities of a sum of Gaussian components.
     *
     * @param components the components
     * @return the velocities
     */
    public static LineVelocities gaussian_sum_velocities(GaussianComponent[] components) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            double[] flat = new double[3 * components.length];
            for (int i = 0; i < components.length; i++) {
                flat[3 * i] = components[i].flux();
                flat[3 * i + 1] = components[i].velocityKmS();
                flat[3 * i + 2] = components[i].sigmaKmS();
            }
            array(args, flat);
            args.values.set(args.values.size() - 1, (long) components.length);
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(9, D));
            args.call("gaussian_sum_velocities");
            return velocities(out);
        }
    }

    /**
     * The parameters of the magnitude form of a double power law.
     *
     * @param phiStarPerDex the normalisation for each dex
     * @param gamma1 the first slope
     * @param gamma2 the second slope
     * @return the parameters
     */
    public static MagParameters double_power_law_mag_parameters(double phiStarPerDex, double gamma1,
            double gamma2) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(D, phiStarPerDex).add(D, gamma1).add(D, gamma2);
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(3, D));
            args.call("double_power_law_mag_parameters");
            return new MagParameters(out.get(D, 0), out.get(D, 8), out.get(D, 16));
        }
    }

    /**
     * The number density by the 1/Va method.
     *
     * @param accessibleVolumesMpc3 the accessible volume of each object in Mpc^3
     * @param binWidth the width of the bin
     * @return the density with its standard deviation
     */
    public static Uncertain one_over_va_density(double[] accessibleVolumesMpc3, double binWidth) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            array(args, accessibleVolumesMpc3).add(D, binWidth);
            MemorySegment out = args.out(Native.UNCERTAIN);
            args.call("one_over_va_density");
            return new Uncertain(out.get(D, 0), out.get(D, 8), Native.caution(out, 16));
        }
    }

    /**
     * The number density of a bin from a count and the accessible volumes.
     *
     * @param count the number of objects
     * @param nodes the nodes of the bin
     * @param accessibleVolumesMpc3 the accessible volumes in Mpc^3
     * @return the density with its standard deviation
     */
    public static Uncertain binned_density(long count, double[] nodes, double[] accessibleVolumesMpc3) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.JAVA_LONG, count);
            array(array(args, nodes), accessibleVolumesMpc3);
            MemorySegment out = args.out(Native.UNCERTAIN);
            args.call("binned_density");
            return new Uncertain(out.get(D, 0), out.get(D, 8), Native.caution(out, 16));
        }
    }
}
