      PROGRAM INSEDR
C     Auto-generated bit-exact parity driver for INSERT (Rusty Etch).
      INTEGER A_NCOL
      INTEGER A_NROW
      INTEGER A_NDOF
      INTEGER A_NGRID
      INTEGER A_JCORE
      REAL A_Z(2048)
      DOUBLE PRECISION A_DZ(2048)
      REAL A_TEMP(9)
      DOUBLE PRECISION A_DTEMP(9)
      INTEGER A_IPR
      INTEGER IDX_K
C     ---- CASE 1 ----
      A_NCOL = 1
      A_NROW = 1
      A_NDOF = 1
      A_NGRID = 1
      A_JCORE = 1
      DO 101 IDX_K = 1, 2048
         A_Z(IDX_K) = 0.0E0
  101 CONTINUE
      A_Z(1) = -2.250000E0
      A_Z(2) = 0.750000E0
      A_Z(3) = -2.250000E0
      A_Z(4) = -2.000000E0
      A_Z(5) = -3.500000E0
      A_Z(6) = 1.250000E0
      A_Z(7) = -0.250000E0
      A_Z(8) = 3.250000E0
      A_Z(9) = 0.750000E0
      A_Z(10) = -0.500000E0
      A_Z(11) = 3.000000E0
      A_Z(12) = 2.500000E0
      A_Z(13) = 3.500000E0
      A_Z(14) = 0.500000E0
      A_Z(15) = 0.500000E0
      A_Z(16) = 0.750000E0
      A_Z(17) = -3.750000E0
      A_Z(18) = 2.750000E0
      A_Z(19) = -0.250000E0
      A_Z(20) = -1.250000E0
      A_Z(21) = -1.250000E0
      A_Z(22) = 1.250000E0
      A_Z(23) = 3.500000E0
      A_Z(24) = 2.750000E0
      A_Z(25) = 2.500000E0
      A_Z(26) = -1.250000E0
      A_Z(27) = -0.500000E0
      A_Z(28) = -2.750000E0
      A_Z(29) = 0.500000E0
      A_Z(30) = 1.500000E0
      A_Z(31) = 3.500000E0
      A_Z(32) = -0.500000E0
      DO 102 IDX_K = 1, 2048
         A_DZ(IDX_K) = 0.0D0
  102 CONTINUE
      A_DZ(1) = -2.500000D0
      A_DZ(2) = -3.000000D0
      A_DZ(3) = 3.500000D0
      A_DZ(4) = 1.500000D0
      A_DZ(5) = 3.250000D0
      A_DZ(6) = 2.000000D0
      A_DZ(7) = -2.250000D0
      A_DZ(8) = 3.000000D0
      A_DZ(9) = 0.750000D0
      A_DZ(10) = -2.250000D0
      A_DZ(11) = 0.250000D0
      A_DZ(12) = -1.750000D0
      A_DZ(13) = -1.750000D0
      A_DZ(14) = 3.750000D0
      A_DZ(15) = -0.500000D0
      A_DZ(16) = 1.000000D0
      A_DZ(17) = 1.750000D0
      A_DZ(18) = -0.750000D0
      A_DZ(19) = 3.000000D0
      A_DZ(20) = -2.750000D0
      A_DZ(21) = -3.250000D0
      A_DZ(22) = 3.750000D0
      A_DZ(23) = -2.250000D0
      A_DZ(24) = -3.500000D0
      A_DZ(25) = -2.750000D0
      A_DZ(26) = -3.500000D0
      A_DZ(27) = -1.500000D0
      A_DZ(28) = -0.500000D0
      A_DZ(29) = -2.750000D0
      A_DZ(30) = 0.250000D0
      A_DZ(31) = 3.500000D0
      A_DZ(32) = 1.500000D0
      DO 103 IDX_K = 1, 9
         A_TEMP(IDX_K) = 0.0E0
  103 CONTINUE
      A_TEMP(1) = 2.250000E0
      A_TEMP(2) = -0.750000E0
      A_TEMP(3) = 3.750000E0
      A_TEMP(4) = 0.250000E0
      A_TEMP(5) = -3.750000E0
      A_TEMP(6) = 0.250000E0
      A_TEMP(7) = -3.750000E0
      A_TEMP(8) = 1.500000E0
      A_TEMP(9) = 1.000000E0
      DO 104 IDX_K = 1, 9
         A_DTEMP(IDX_K) = 0.0D0
  104 CONTINUE
      A_DTEMP(1) = 1.000000D0
      A_DTEMP(2) = -2.250000D0
      A_DTEMP(3) = 2.750000D0
      A_DTEMP(4) = -1.250000D0
      A_DTEMP(5) = -3.000000D0
      A_DTEMP(6) = 1.500000D0
      A_DTEMP(7) = 1.250000D0
      A_DTEMP(8) = -2.500000D0
      A_DTEMP(9) = 2.250000D0
      A_IPR = 1
      CALL INSERT(A_NCOL, A_NROW, A_NDOF, A_NGRID, A_JCORE, A_Z, A_DZ, A_TEMP, A_DTEMP, A_IPR)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 2 ----
      A_NCOL = 2
      A_NROW = 2
      A_NDOF = 3
      A_NGRID = 4
      A_JCORE = 10
      DO 107 IDX_K = 1, 2048
         A_Z(IDX_K) = 0.0E0
  107 CONTINUE
      A_Z(1) = 0.000000E0
      A_Z(2) = 0.000000E0
      A_Z(3) = 0.000000E0
      A_Z(4) = 2.500000E0
      A_Z(5) = 1.000000E0
      A_Z(6) = 0.500000E0
      A_Z(7) = 2.000000E0
      A_Z(8) = 1.500000E0
      A_Z(9) = 3.750000E0
      A_Z(10) = 2.500000E0
      A_Z(11) = 0.750000E0
      A_Z(12) = -3.750000E0
      A_Z(13) = -2.000000E0
      A_Z(14) = 2.250000E0
      A_Z(15) = -0.250000E0
      A_Z(16) = 1.000000E0
      A_Z(17) = -1.000000E0
      A_Z(18) = 2.500000E0
      A_Z(19) = -3.500000E0
      A_Z(20) = -0.500000E0
      A_Z(21) = -0.750000E0
      A_Z(22) = 1.250000E0
      A_Z(23) = -1.500000E0
      A_Z(24) = 3.500000E0
      A_Z(25) = 0.500000E0
      A_Z(26) = 0.500000E0
      A_Z(27) = 3.750000E0
      A_Z(28) = -0.500000E0
      A_Z(29) = -2.250000E0
      A_Z(30) = -1.750000E0
      A_Z(31) = -3.000000E0
      A_Z(32) = 0.750000E0
      DO 108 IDX_K = 1, 2048
         A_DZ(IDX_K) = 0.0D0
  108 CONTINUE
      A_DZ(1) = 0.000000D0
      A_DZ(2) = 0.000000D0
      A_DZ(3) = 0.000000D0
      A_DZ(4) = 2.750000D0
      A_DZ(5) = 2.500000D0
      A_DZ(6) = 2.500000D0
      A_DZ(7) = 2.500000D0
      A_DZ(8) = 3.250000D0
      A_DZ(9) = 0.750000D0
      A_DZ(10) = 0.750000D0
      A_DZ(11) = 0.000000D0
      A_DZ(12) = 2.750000D0
      A_DZ(13) = -0.250000D0
      A_DZ(14) = 0.750000D0
      A_DZ(15) = -2.250000D0
      A_DZ(16) = 3.250000D0
      A_DZ(17) = -3.500000D0
      A_DZ(18) = -2.500000D0
      A_DZ(19) = -3.500000D0
      A_DZ(20) = 3.250000D0
      A_DZ(21) = -0.500000D0
      A_DZ(22) = 0.250000D0
      A_DZ(23) = -3.250000D0
      A_DZ(24) = -2.500000D0
      A_DZ(25) = 3.250000D0
      A_DZ(26) = -2.000000D0
      A_DZ(27) = -2.500000D0
      A_DZ(28) = -0.750000D0
      A_DZ(29) = -1.750000D0
      A_DZ(30) = 0.000000D0
      A_DZ(31) = -2.000000D0
      A_DZ(32) = -0.250000D0
      DO 109 IDX_K = 1, 9
         A_TEMP(IDX_K) = 0.0E0
  109 CONTINUE
      A_TEMP(1) = 0.000000E0
      A_TEMP(2) = 0.000000E0
      A_TEMP(3) = 0.000000E0
      A_TEMP(4) = -3.500000E0
      A_TEMP(5) = -2.000000E0
      A_TEMP(6) = -1.750000E0
      A_TEMP(7) = 3.750000E0
      A_TEMP(8) = 1.750000E0
      A_TEMP(9) = 3.000000E0
      DO 110 IDX_K = 1, 9
         A_DTEMP(IDX_K) = 0.0D0
  110 CONTINUE
      A_DTEMP(1) = 0.000000D0
      A_DTEMP(2) = 0.000000D0
      A_DTEMP(3) = 0.000000D0
      A_DTEMP(4) = -1.500000D0
      A_DTEMP(5) = 2.500000D0
      A_DTEMP(6) = 2.250000D0
      A_DTEMP(7) = 1.500000D0
      A_DTEMP(8) = 1.250000D0
      A_DTEMP(9) = 3.250000D0
      A_IPR = 2
      CALL INSERT(A_NCOL, A_NROW, A_NDOF, A_NGRID, A_JCORE, A_Z, A_DZ, A_TEMP, A_DTEMP, A_IPR)
      WRITE (6, 900) 2
      DO 111 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  112 CONTINUE
C     ---- CASE 3 ----
      A_NCOL = 2
      A_NROW = 2
      A_NDOF = 3
      A_NGRID = 6
      A_JCORE = 5
      DO 113 IDX_K = 1, 2048
         A_Z(IDX_K) = 0.0E0
  113 CONTINUE
      A_Z(1) = 0.750000E0
      A_Z(2) = 3.000000E0
      A_Z(3) = -2.250000E0
      A_Z(4) = 1.500000E0
      A_Z(5) = -3.750000E0
      A_Z(6) = 1.000000E0
      A_Z(7) = 0.250000E0
      A_Z(8) = 0.750000E0
      A_Z(9) = 0.750000E0
      A_Z(10) = 2.250000E0
      A_Z(11) = -2.750000E0
      A_Z(12) = -2.000000E0
      A_Z(13) = 1.000000E0
      A_Z(14) = 1.250000E0
      A_Z(15) = 2.250000E0
      A_Z(16) = 2.000000E0
      A_Z(17) = -0.750000E0
      A_Z(18) = 1.000000E0
      A_Z(19) = 3.750000E0
      A_Z(20) = 2.500000E0
      A_Z(21) = -3.500000E0
      A_Z(22) = -3.750000E0
      A_Z(23) = -3.500000E0
      A_Z(24) = 3.250000E0
      A_Z(25) = -2.500000E0
      A_Z(26) = 1.750000E0
      A_Z(27) = 2.000000E0
      A_Z(28) = 3.250000E0
      A_Z(29) = 0.750000E0
      A_Z(30) = -3.250000E0
      A_Z(31) = 3.500000E0
      A_Z(32) = 2.750000E0
      DO 114 IDX_K = 1, 2048
         A_DZ(IDX_K) = 0.0D0
  114 CONTINUE
      A_DZ(1) = 2.250000D0
      A_DZ(2) = -1.750000D0
      A_DZ(3) = -3.000000D0
      A_DZ(4) = -0.500000D0
      A_DZ(5) = -0.500000D0
      A_DZ(6) = -3.750000D0
      A_DZ(7) = -1.500000D0
      A_DZ(8) = 2.250000D0
      A_DZ(9) = 2.250000D0
      A_DZ(10) = -3.000000D0
      A_DZ(11) = 2.500000D0
      A_DZ(12) = 2.500000D0
      A_DZ(13) = -2.000000D0
      A_DZ(14) = 1.250000D0
      A_DZ(15) = 0.250000D0
      A_DZ(16) = -1.500000D0
      A_DZ(17) = 3.750000D0
      A_DZ(18) = -3.750000D0
      A_DZ(19) = 2.250000D0
      A_DZ(20) = -3.250000D0
      A_DZ(21) = -2.250000D0
      A_DZ(22) = -0.250000D0
      A_DZ(23) = -1.250000D0
      A_DZ(24) = -0.250000D0
      A_DZ(25) = -2.000000D0
      A_DZ(26) = -2.500000D0
      A_DZ(27) = 0.750000D0
      A_DZ(28) = -1.500000D0
      A_DZ(29) = -3.250000D0
      A_DZ(30) = 0.250000D0
      A_DZ(31) = -2.750000D0
      A_DZ(32) = -0.500000D0
      DO 115 IDX_K = 1, 9
         A_TEMP(IDX_K) = 0.0E0
  115 CONTINUE
      A_TEMP(1) = -1.500000E0
      A_TEMP(2) = 1.000000E0
      A_TEMP(3) = 3.750000E0
      A_TEMP(4) = 2.500000E0
      A_TEMP(5) = 0.750000E0
      A_TEMP(6) = 3.250000E0
      A_TEMP(7) = 1.500000E0
      A_TEMP(8) = 1.250000E0
      A_TEMP(9) = 0.750000E0
      DO 116 IDX_K = 1, 9
         A_DTEMP(IDX_K) = 0.0D0
  116 CONTINUE
      A_DTEMP(1) = -1.750000D0
      A_DTEMP(2) = 2.750000D0
      A_DTEMP(3) = -3.000000D0
      A_DTEMP(4) = -0.250000D0
      A_DTEMP(5) = -1.500000D0
      A_DTEMP(6) = 3.000000D0
      A_DTEMP(7) = 0.750000D0
      A_DTEMP(8) = -3.250000D0
      A_DTEMP(9) = -3.500000D0
      A_IPR = 1
      CALL INSERT(A_NCOL, A_NROW, A_NDOF, A_NGRID, A_JCORE, A_Z, A_DZ, A_TEMP, A_DTEMP, A_IPR)
      WRITE (6, 900) 3
      DO 117 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  118 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
