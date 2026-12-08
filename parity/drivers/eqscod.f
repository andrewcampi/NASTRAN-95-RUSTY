      PROGRAM EQSCDR
C     Auto-generated bit-exact parity driver for EQSCOD (Rusty Etch).
      INTEGER A_LOC
      INTEGER A_N
      INTEGER A_Z(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_LOC = 4
      A_N = 4
      DO 101 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  101 CONTINUE
      A_Z(1) = 1
      A_Z(2) = 2
      A_Z(3) = 3
      A_Z(4) = 4
      A_Z(5) = 1
      A_Z(6) = 2
      A_Z(7) = 3
      A_Z(8) = 4
      A_Z(9) = 1
      A_Z(10) = 2
      A_Z(11) = 3
      A_Z(12) = 4
      A_Z(13) = 1
      A_Z(14) = 2
      A_Z(15) = 3
      A_Z(16) = 4
      A_Z(17) = 1
      A_Z(18) = 2
      A_Z(19) = 3
      A_Z(20) = 4
      A_Z(21) = 1
      A_Z(22) = 2
      A_Z(23) = 3
      A_Z(24) = 4
      A_Z(25) = 1
      A_Z(26) = 2
      A_Z(27) = 3
      A_Z(28) = 4
      A_Z(29) = 1
      A_Z(30) = 2
      A_Z(31) = 3
      A_Z(32) = 4
      CALL EQSCOD(A_LOC, A_N, A_Z)
      WRITE (6, 900) 1
      DO 102 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      A_LOC = 1
      A_N = 3
      DO 103 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  103 CONTINUE
      A_Z(1) = 4
      A_Z(2) = 1
      A_Z(3) = 2
      A_Z(4) = 3
      A_Z(5) = 4
      A_Z(6) = 1
      A_Z(7) = 2
      A_Z(8) = 3
      A_Z(9) = 4
      A_Z(10) = 1
      A_Z(11) = 2
      A_Z(12) = 3
      A_Z(13) = 4
      A_Z(14) = 1
      A_Z(15) = 2
      A_Z(16) = 3
      A_Z(17) = 4
      A_Z(18) = 1
      A_Z(19) = 2
      A_Z(20) = 3
      A_Z(21) = 4
      A_Z(22) = 1
      A_Z(23) = 2
      A_Z(24) = 3
      A_Z(25) = 4
      A_Z(26) = 1
      A_Z(27) = 2
      A_Z(28) = 3
      A_Z(29) = 4
      A_Z(30) = 1
      A_Z(31) = 2
      A_Z(32) = 3
      CALL EQSCOD(A_LOC, A_N, A_Z)
      WRITE (6, 900) 2
      DO 104 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      A_LOC = 4
      A_N = 6
      DO 105 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  105 CONTINUE
      A_Z(1) = 3
      A_Z(2) = 4
      A_Z(3) = 1
      A_Z(4) = 2
      A_Z(5) = 3
      A_Z(6) = 4
      A_Z(7) = 1
      A_Z(8) = 2
      A_Z(9) = 3
      A_Z(10) = 4
      A_Z(11) = 1
      A_Z(12) = 2
      A_Z(13) = 3
      A_Z(14) = 4
      A_Z(15) = 1
      A_Z(16) = 2
      A_Z(17) = 3
      A_Z(18) = 4
      A_Z(19) = 1
      A_Z(20) = 2
      A_Z(21) = 3
      A_Z(22) = 4
      A_Z(23) = 1
      A_Z(24) = 2
      A_Z(25) = 3
      A_Z(26) = 4
      A_Z(27) = 1
      A_Z(28) = 2
      A_Z(29) = 3
      A_Z(30) = 4
      A_Z(31) = 1
      A_Z(32) = 2
      CALL EQSCOD(A_LOC, A_N, A_Z)
      WRITE (6, 900) 3
      DO 106 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
