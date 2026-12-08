      PROGRAM CNSTDR
C     Auto-generated bit-exact parity driver for CNSTDD (Rusty Etch).
      INTEGER CMN_CONDAD(2048)
      COMMON /CONDAD/ CMN_CONDAD
      INTEGER CMN_CONDAS(2048)
      COMMON /CONDAS/ CMN_CONDAS
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_CONDAD(IDX_K) = 0
  101 CONTINUE
      CMN_CONDAD(1) = 1
      CMN_CONDAD(2) = 2
      CMN_CONDAD(3) = 3
      CMN_CONDAD(4) = 4
      CMN_CONDAD(5) = 5
      CMN_CONDAD(6) = 6
      CMN_CONDAD(7) = 0
      CMN_CONDAD(8) = 1
      CMN_CONDAD(9) = 2
      CMN_CONDAD(10) = 3
      CMN_CONDAD(11) = 4
      CMN_CONDAD(12) = 5
      CMN_CONDAD(13) = 6
      CMN_CONDAD(14) = 0
      CMN_CONDAD(15) = 1
      CMN_CONDAD(16) = 2
      DO 102 IDX_K = 1, 2048
         CMN_CONDAS(IDX_K) = 0
  102 CONTINUE
      CMN_CONDAS(1) = 1
      CMN_CONDAS(2) = 2
      CMN_CONDAS(3) = 3
      CMN_CONDAS(4) = 4
      CMN_CONDAS(5) = 5
      CMN_CONDAS(6) = 6
      CMN_CONDAS(7) = 0
      CMN_CONDAS(8) = 1
      CMN_CONDAS(9) = 2
      CMN_CONDAS(10) = 3
      CMN_CONDAS(11) = 4
      CMN_CONDAS(12) = 5
      CMN_CONDAS(13) = 6
      CMN_CONDAS(14) = 0
      CMN_CONDAS(15) = 1
      CMN_CONDAS(16) = 2
      CALL CNSTDD
      WRITE (6, 900) 1
      DO 103 IDX_K = 1, 2048
         IF (CMN_CONDAD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAD', IDX_K, CMN_CONDAD(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (CMN_CONDAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAS', IDX_K, CMN_CONDAS(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_CONDAD(IDX_K) = 0
  105 CONTINUE
      CMN_CONDAD(1) = 4
      CMN_CONDAD(2) = 5
      CMN_CONDAD(3) = 6
      CMN_CONDAD(4) = 0
      CMN_CONDAD(5) = 1
      CMN_CONDAD(6) = 2
      CMN_CONDAD(7) = 3
      CMN_CONDAD(8) = 4
      CMN_CONDAD(9) = 5
      CMN_CONDAD(10) = 6
      CMN_CONDAD(11) = 0
      CMN_CONDAD(12) = 1
      CMN_CONDAD(13) = 2
      CMN_CONDAD(14) = 3
      CMN_CONDAD(15) = 4
      CMN_CONDAD(16) = 5
      DO 106 IDX_K = 1, 2048
         CMN_CONDAS(IDX_K) = 0
  106 CONTINUE
      CMN_CONDAS(1) = 4
      CMN_CONDAS(2) = 5
      CMN_CONDAS(3) = 6
      CMN_CONDAS(4) = 0
      CMN_CONDAS(5) = 1
      CMN_CONDAS(6) = 2
      CMN_CONDAS(7) = 3
      CMN_CONDAS(8) = 4
      CMN_CONDAS(9) = 5
      CMN_CONDAS(10) = 6
      CMN_CONDAS(11) = 0
      CMN_CONDAS(12) = 1
      CMN_CONDAS(13) = 2
      CMN_CONDAS(14) = 3
      CMN_CONDAS(15) = 4
      CMN_CONDAS(16) = 5
      CALL CNSTDD
      WRITE (6, 900) 2
      DO 107 IDX_K = 1, 2048
         IF (CMN_CONDAD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAD', IDX_K, CMN_CONDAD(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_CONDAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAS', IDX_K, CMN_CONDAS(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_CONDAD(IDX_K) = 0
  109 CONTINUE
      CMN_CONDAD(1) = 0
      CMN_CONDAD(2) = 1
      CMN_CONDAD(3) = 2
      CMN_CONDAD(4) = 3
      CMN_CONDAD(5) = 4
      CMN_CONDAD(6) = 5
      CMN_CONDAD(7) = 6
      CMN_CONDAD(8) = 0
      CMN_CONDAD(9) = 1
      CMN_CONDAD(10) = 2
      CMN_CONDAD(11) = 3
      CMN_CONDAD(12) = 4
      CMN_CONDAD(13) = 5
      CMN_CONDAD(14) = 6
      CMN_CONDAD(15) = 0
      CMN_CONDAD(16) = 1
      DO 110 IDX_K = 1, 2048
         CMN_CONDAS(IDX_K) = 0
  110 CONTINUE
      CMN_CONDAS(1) = 0
      CMN_CONDAS(2) = 1
      CMN_CONDAS(3) = 2
      CMN_CONDAS(4) = 3
      CMN_CONDAS(5) = 4
      CMN_CONDAS(6) = 5
      CMN_CONDAS(7) = 6
      CMN_CONDAS(8) = 0
      CMN_CONDAS(9) = 1
      CMN_CONDAS(10) = 2
      CMN_CONDAS(11) = 3
      CMN_CONDAS(12) = 4
      CMN_CONDAS(13) = 5
      CMN_CONDAS(14) = 6
      CMN_CONDAS(15) = 0
      CMN_CONDAS(16) = 1
      CALL CNSTDD
      WRITE (6, 900) 3
      DO 111 IDX_K = 1, 2048
         IF (CMN_CONDAD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAD', IDX_K, CMN_CONDAD(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_CONDAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CONDAS', IDX_K, CMN_CONDAS(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
