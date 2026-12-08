      PROGRAM ZERODR
C     Auto-generated bit-exact parity driver for ZEROC (Rusty Etch).
      INTEGER A_IZ(2048)
      INTEGER A_N
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         A_IZ(IDX_K) = 0
  101 CONTINUE
      A_IZ(1) = 4
      A_IZ(2) = -8
      A_IZ(3) = 4
      A_IZ(4) = -10
      A_IZ(5) = 1
      A_IZ(6) = 7
      A_IZ(7) = 14
      A_IZ(8) = 20
      A_IZ(9) = 10
      A_IZ(10) = -8
      A_IZ(11) = 9
      A_IZ(12) = -5
      A_IZ(13) = 11
      A_IZ(14) = 17
      A_IZ(15) = -5
      A_IZ(16) = 13
      A_IZ(17) = 7
      A_IZ(18) = 6
      A_IZ(19) = -3
      A_IZ(20) = 16
      A_IZ(21) = 16
      A_IZ(22) = -9
      A_IZ(23) = 15
      A_IZ(24) = -7
      A_IZ(25) = -2
      A_IZ(26) = -1
      A_IZ(27) = -7
      A_IZ(28) = 18
      A_IZ(29) = -10
      A_IZ(30) = -10
      A_IZ(31) = 16
      A_IZ(32) = 2
      A_N = 4
      CALL ZEROC(A_IZ, A_N)
      WRITE (6, 900) 1
      DO 102 IDX_K = 1, 2048
         IF (A_IZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IZ', IDX_K, A_IZ(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         A_IZ(IDX_K) = 0
  103 CONTINUE
      A_IZ(1) = 8
      A_IZ(2) = 0
      A_IZ(3) = 3
      A_IZ(4) = -8
      A_IZ(5) = 12
      A_IZ(6) = 1
      A_IZ(7) = 12
      A_IZ(8) = 5
      A_IZ(9) = -5
      A_IZ(10) = 14
      A_IZ(11) = 15
      A_IZ(12) = 3
      A_IZ(13) = 3
      A_IZ(14) = 6
      A_IZ(15) = -10
      A_IZ(16) = 3
      A_IZ(17) = 19
      A_IZ(18) = 2
      A_IZ(19) = -8
      A_IZ(20) = -1
      A_IZ(21) = -6
      A_IZ(22) = 10
      A_IZ(23) = 12
      A_IZ(24) = 1
      A_IZ(25) = 19
      A_IZ(26) = 1
      A_IZ(27) = 3
      A_IZ(28) = -5
      A_IZ(29) = 15
      A_IZ(30) = 0
      A_IZ(31) = 8
      A_IZ(32) = 3
      A_N = 3
      CALL ZEROC(A_IZ, A_N)
      WRITE (6, 900) 2
      DO 104 IDX_K = 1, 2048
         IF (A_IZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IZ', IDX_K, A_IZ(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         A_IZ(IDX_K) = 0
  105 CONTINUE
      A_IZ(1) = -10
      A_IZ(2) = 10
      A_IZ(3) = -10
      A_IZ(4) = 3
      A_IZ(5) = -2
      A_IZ(6) = -10
      A_IZ(7) = -6
      A_IZ(8) = 3
      A_IZ(9) = 1
      A_IZ(10) = 9
      A_IZ(11) = 19
      A_IZ(12) = 7
      A_IZ(13) = 1
      A_IZ(14) = 15
      A_IZ(15) = -1
      A_IZ(16) = 10
      A_IZ(17) = 2
      A_IZ(18) = 11
      A_IZ(19) = 11
      A_IZ(20) = -7
      A_IZ(21) = 19
      A_IZ(22) = -1
      A_IZ(23) = 20
      A_IZ(24) = 20
      A_IZ(25) = -4
      A_IZ(26) = 16
      A_IZ(27) = -5
      A_IZ(28) = -3
      A_IZ(29) = -4
      A_IZ(30) = 19
      A_IZ(31) = 6
      A_IZ(32) = -3
      A_N = 6
      CALL ZEROC(A_IZ, A_N)
      WRITE (6, 900) 3
      DO 106 IDX_K = 1, 2048
         IF (A_IZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IZ', IDX_K, A_IZ(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
