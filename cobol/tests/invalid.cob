*> One invalid input for each plain function (NaN for each number, an unknown key for a set): the call
*> gives the error kind and the name of the argument, and the process goes on.
IDENTIFICATION DIVISION.
PROGRAM-ID. INVALID-INPUTS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmagn_status.cpy".
COPY "rmagn_constants.cpy".
COPY "rmagn_ws.cpy".
01 IV-NAME PIC X(128).
01 IV-NAME-LEN USAGE BINARY-LONG.
01 IV-ARGUMENT PIC X(128).
01 IV-WHICH-ARGUMENT USAGE BINARY-LONG VALUE 0.
01 IV-ARGUMENT-CAP USAGE BINARY-C-LONG UNSIGNED VALUE 128.
01 N-CHECKED USAGE BINARY-LONG VALUE 0.
01 N-FAILED USAGE BINARY-LONG VALUE 0.
PROCEDURE DIVISION.
MAIN.
    COPY "rmagn_invalid.cpy".
    DISPLAY "invalid: " N-CHECKED " functions checked, " N-FAILED " failed"
    IF N-CHECKED < 50
        DISPLAY "invalid: too few functions were checked"
        MOVE 1 TO N-FAILED
    END-IF
    *> A CALL sets RETURN-CODE to the value of the C function: set it for the process.
    MOVE 0 TO RETURN-CODE
    IF N-FAILED > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

CHECK-INVALID.
    ADD 1 TO N-CHECKED
    IF RM-STATUS = 0
        DISPLAY "invalid: no error for " IV-NAME(1:IV-NAME-LEN)
        ADD 1 TO N-FAILED
    ELSE
        IF RM-DETAIL-KIND NOT = RM-STATUS
            DISPLAY "invalid: the detail has another kind for " IV-NAME(1:IV-NAME-LEN)
            ADD 1 TO N-FAILED
        END-IF
        CALL "rm_agn_cobol_detail_text" USING BY REFERENCE RM-DETAIL BY VALUE IV-WHICH-ARGUMENT
            BY REFERENCE IV-ARGUMENT BY VALUE IV-ARGUMENT-CAP
        *> An unknown set key gives the kind only (the argument is the key itself).
        IF RM-STATUS NOT = RM-AGN-CONFIG-UNKNOWN-SET
            IF IV-ARGUMENT = SPACES
                DISPLAY "invalid: no argument name for " IV-NAME(1:IV-NAME-LEN)
                ADD 1 TO N-FAILED
            END-IF
        END-IF
    END-IF.

COPY "rmagn_calls.cpy".
