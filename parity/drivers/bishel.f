      PROGRAM BISHDR
C     Auto-generated bit-exact parity driver for BISHEL (Rusty Etch).
      INTEGER A_LIST(2048)
      INTEGER A_NENT
      INTEGER A_NTERM
      INTEGER A_ARRAY(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  101 CONTINUE
      A_LIST(1) = 1
      A_LIST(2) = 2
      A_LIST(3) = 3
      A_LIST(4) = 4
      A_LIST(5) = 1
      A_LIST(6) = 2
      A_LIST(7) = 3
      A_LIST(8) = 4
      A_LIST(9) = 1
      A_LIST(10) = 2
      A_LIST(11) = 3
      A_LIST(12) = 4
      A_LIST(13) = 1
      A_LIST(14) = 2
      A_LIST(15) = 3
      A_LIST(16) = 4
      A_LIST(17) = 1
      A_LIST(18) = 2
      A_LIST(19) = 3
      A_LIST(20) = 4
      A_LIST(21) = 1
      A_LIST(22) = 2
      A_LIST(23) = 3
      A_LIST(24) = 4
      A_LIST(25) = 1
      A_LIST(26) = 2
      A_LIST(27) = 3
      A_LIST(28) = 4
      A_LIST(29) = 1
      A_LIST(30) = 2
      A_LIST(31) = 3
      A_LIST(32) = 4
      A_NENT = 2
      A_NTERM = 3
      DO 102 IDX_K = 1, 2048
         A_ARRAY(IDX_K) = 0
  102 CONTINUE
      A_ARRAY(1) = 1
      A_ARRAY(2) = 2
      A_ARRAY(3) = 3
      A_ARRAY(4) = 4
      A_ARRAY(5) = 1
      A_ARRAY(6) = 2
      A_ARRAY(7) = 3
      A_ARRAY(8) = 4
      A_ARRAY(9) = 1
      A_ARRAY(10) = 2
      A_ARRAY(11) = 3
      A_ARRAY(12) = 4
      A_ARRAY(13) = 1
      A_ARRAY(14) = 2
      A_ARRAY(15) = 3
      A_ARRAY(16) = 4
      A_ARRAY(17) = 1
      A_ARRAY(18) = 2
      A_ARRAY(19) = 3
      A_ARRAY(20) = 4
      A_ARRAY(21) = 1
      A_ARRAY(22) = 2
      A_ARRAY(23) = 3
      A_ARRAY(24) = 4
      A_ARRAY(25) = 1
      A_ARRAY(26) = 2
      A_ARRAY(27) = 3
      A_ARRAY(28) = 4
      A_ARRAY(29) = 1
      A_ARRAY(30) = 2
      A_ARRAY(31) = 3
      A_ARRAY(32) = 4
      CALL BISHEL(A_LIST, A_NENT, A_NTERM, A_ARRAY, *103)
      RET_ALT = 0
      GO TO 104
  103 RET_ALT = 1
      GO TO 104
  104 CONTINUE
      WRITE (6, 900) 1
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'NENT', 1, A_NENT
      WRITE (6, 908) 'NTERM', 1, A_NTERM
      DO 105 IDX_K = 1, 2048
         IF (A_ARRAY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ARRAY', IDX_K, A_ARRAY(IDX_K)
         END IF
  105 CONTINUE
C     ---- CASE 2 ----
      DO 106 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  106 CONTINUE
      A_LIST(1) = 4
      A_LIST(2) = 1
      A_LIST(3) = 2
      A_LIST(4) = 3
      A_LIST(5) = 4
      A_LIST(6) = 1
      A_LIST(7) = 2
      A_LIST(8) = 3
      A_LIST(9) = 4
      A_LIST(10) = 1
      A_LIST(11) = 2
      A_LIST(12) = 3
      A_LIST(13) = 4
      A_LIST(14) = 1
      A_LIST(15) = 2
      A_LIST(16) = 3
      A_LIST(17) = 4
      A_LIST(18) = 1
      A_LIST(19) = 2
      A_LIST(20) = 3
      A_LIST(21) = 4
      A_LIST(22) = 1
      A_LIST(23) = 2
      A_LIST(24) = 3
      A_LIST(25) = 4
      A_LIST(26) = 1
      A_LIST(27) = 2
      A_LIST(28) = 3
      A_LIST(29) = 4
      A_LIST(30) = 1
      A_LIST(31) = 2
      A_LIST(32) = 3
      A_NENT = 1
      A_NTERM = 1
      DO 107 IDX_K = 1, 2048
         A_ARRAY(IDX_K) = 0
  107 CONTINUE
      A_ARRAY(1) = 4
      A_ARRAY(2) = 1
      A_ARRAY(3) = 2
      A_ARRAY(4) = 3
      A_ARRAY(5) = 4
      A_ARRAY(6) = 1
      A_ARRAY(7) = 2
      A_ARRAY(8) = 3
      A_ARRAY(9) = 4
      A_ARRAY(10) = 1
      A_ARRAY(11) = 2
      A_ARRAY(12) = 3
      A_ARRAY(13) = 4
      A_ARRAY(14) = 1
      A_ARRAY(15) = 2
      A_ARRAY(16) = 3
      A_ARRAY(17) = 4
      A_ARRAY(18) = 1
      A_ARRAY(19) = 2
      A_ARRAY(20) = 3
      A_ARRAY(21) = 4
      A_ARRAY(22) = 1
      A_ARRAY(23) = 2
      A_ARRAY(24) = 3
      A_ARRAY(25) = 4
      A_ARRAY(26) = 1
      A_ARRAY(27) = 2
      A_ARRAY(28) = 3
      A_ARRAY(29) = 4
      A_ARRAY(30) = 1
      A_ARRAY(31) = 2
      A_ARRAY(32) = 3
      CALL BISHEL(A_LIST, A_NENT, A_NTERM, A_ARRAY, *108)
      RET_ALT = 0
      GO TO 109
  108 RET_ALT = 1
      GO TO 109
  109 CONTINUE
      WRITE (6, 900) 2
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'NENT', 1, A_NENT
      WRITE (6, 908) 'NTERM', 1, A_NTERM
      DO 110 IDX_K = 1, 2048
         IF (A_ARRAY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ARRAY', IDX_K, A_ARRAY(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 3 ----
      DO 111 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  111 CONTINUE
      A_LIST(1) = 3
      A_LIST(2) = 4
      A_LIST(3) = 1
      A_LIST(4) = 2
      A_LIST(5) = 3
      A_LIST(6) = 4
      A_LIST(7) = 1
      A_LIST(8) = 2
      A_LIST(9) = 3
      A_LIST(10) = 4
      A_LIST(11) = 1
      A_LIST(12) = 2
      A_LIST(13) = 3
      A_LIST(14) = 4
      A_LIST(15) = 1
      A_LIST(16) = 2
      A_LIST(17) = 3
      A_LIST(18) = 4
      A_LIST(19) = 1
      A_LIST(20) = 2
      A_LIST(21) = 3
      A_LIST(22) = 4
      A_LIST(23) = 1
      A_LIST(24) = 2
      A_LIST(25) = 3
      A_LIST(26) = 4
      A_LIST(27) = 1
      A_LIST(28) = 2
      A_LIST(29) = 3
      A_LIST(30) = 4
      A_LIST(31) = 1
      A_LIST(32) = 2
      A_NENT = 3
      A_NTERM = 4
      DO 112 IDX_K = 1, 2048
         A_ARRAY(IDX_K) = 0
  112 CONTINUE
      A_ARRAY(1) = 3
      A_ARRAY(2) = 4
      A_ARRAY(3) = 1
      A_ARRAY(4) = 2
      A_ARRAY(5) = 3
      A_ARRAY(6) = 4
      A_ARRAY(7) = 1
      A_ARRAY(8) = 2
      A_ARRAY(9) = 3
      A_ARRAY(10) = 4
      A_ARRAY(11) = 1
      A_ARRAY(12) = 2
      A_ARRAY(13) = 3
      A_ARRAY(14) = 4
      A_ARRAY(15) = 1
      A_ARRAY(16) = 2
      A_ARRAY(17) = 3
      A_ARRAY(18) = 4
      A_ARRAY(19) = 1
      A_ARRAY(20) = 2
      A_ARRAY(21) = 3
      A_ARRAY(22) = 4
      A_ARRAY(23) = 1
      A_ARRAY(24) = 2
      A_ARRAY(25) = 3
      A_ARRAY(26) = 4
      A_ARRAY(27) = 1
      A_ARRAY(28) = 2
      A_ARRAY(29) = 3
      A_ARRAY(30) = 4
      A_ARRAY(31) = 1
      A_ARRAY(32) = 2
      CALL BISHEL(A_LIST, A_NENT, A_NTERM, A_ARRAY, *113)
      RET_ALT = 0
      GO TO 114
  113 RET_ALT = 1
      GO TO 114
  114 CONTINUE
      WRITE (6, 900) 3
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'NENT', 1, A_NENT
      WRITE (6, 908) 'NTERM', 1, A_NTERM
      DO 115 IDX_K = 1, 2048
         IF (A_ARRAY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ARRAY', IDX_K, A_ARRAY(IDX_K)
         END IF
  115 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
