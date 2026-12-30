*> The forms with an uncertainty: the "-U" form and the "-PROPAGATE" form of eddington_ratio agree, a
*> zero standard deviation gives the value of the plain call, and a negative standard deviation is refused.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN-FORMS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmagn_status.cpy".
COPY "rmagn_constants.cpy".
COPY "rmagn_ws.cpy".
01 PLAIN-VALUE USAGE COMP-2.
01 U-VALUE USAGE COMP-2.
01 U-STD USAGE COMP-2.
01 TOL USAGE COMP-2 VALUE 1.0E-12.
01 AGREE USAGE BINARY-LONG.
01 N-FAILED USAGE BINARY-LONG VALUE 0.
PROCEDURE DIVISION.
MAIN.
    PERFORM RM-AGN-SETTINGS-DEFAULT
    MOVE 1.0E46 TO RM-LUMINOSITY-BOL-ERG-S
    MOVE 1.0E8 TO RM-MASS-MSUN
    PERFORM RM-AGN-EDDINGTON-RATIO-WITH
    PERFORM CHECK-OK
    MOVE RM-OUT-VALUE TO PLAIN-VALUE
    *> The "-U" form with a standard deviation on each input.
    MOVE 1.0E46 TO RM-M-LUMINOSITY-BOL-ERG-S-VALUE
    MOVE 1.0E45 TO RM-M-LUMINOSITY-BOL-ERG-S-STD-DEV
    MOVE 1.0E8 TO RM-M-MASS-MSUN-VALUE
    MOVE 1.0E7 TO RM-M-MASS-MSUN-STD-DEV
    PERFORM RM-AGN-EDDINGTON-RATIO-U
    PERFORM CHECK-OK
    MOVE RM-OUT-UNCERTAIN-VALUE TO U-VALUE
    MOVE RM-OUT-UNCERTAIN-STD-DEV TO U-STD
    CALL "rm_agn_cobol_close" USING BY VALUE U-VALUE PLAIN-VALUE TOL RETURNING AGREE
    IF AGREE NOT = 1 OR U-STD <= 0
        DISPLAY "uncertain: the -U form gave a wrong value or standard deviation"
        ADD 1 TO N-FAILED
    END-IF
    *> The "-PROPAGATE" form with the identity correlation: the same standard deviation.
    MOVE 1.0E46 TO RM-VALUES-E(1)
    MOVE 1.0E8 TO RM-VALUES-E(2)
    MOVE 1.0E45 TO RM-STD-DEVS-E(1)
    MOVE 1.0E7 TO RM-STD-DEVS-E(2)
    MOVE 1 TO RM-CORRELATION-E(1)
    MOVE 0 TO RM-CORRELATION-E(2)
    MOVE 0 TO RM-CORRELATION-E(3)
    MOVE 1 TO RM-CORRELATION-E(4)
    PERFORM RM-AGN-EDDINGTON-RATIO-PROPAGATE
    PERFORM CHECK-OK
    CALL "rm_agn_cobol_close" USING BY VALUE RM-OUT-UNCERTAIN-STD-DEV U-STD TOL RETURNING AGREE
    IF AGREE NOT = 1
        DISPLAY "uncertain: the -PROPAGATE form gave another standard deviation"
        ADD 1 TO N-FAILED
    END-IF
    *> A negative standard deviation: the error kind, no stop.
    MOVE -1.0E7 TO RM-M-MASS-MSUN-STD-DEV
    PERFORM RM-AGN-EDDINGTON-RATIO-U
    IF RM-STATUS NOT = RM-AGN-BAD-STD-DEV
        DISPLAY "uncertain: a negative standard deviation gave status " RM-STATUS
        ADD 1 TO N-FAILED
    END-IF
    DISPLAY "uncertain: " N-FAILED " failed"
    *> A CALL sets RETURN-CODE to the value of the C function: set it for the process.
    MOVE 0 TO RETURN-CODE
    IF N-FAILED > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

CHECK-OK.
    IF RM-STATUS NOT = 0
        DISPLAY "uncertain: status " RM-STATUS
        ADD 1 TO N-FAILED
    END-IF.

COPY "rmagn_calls.cpy".
