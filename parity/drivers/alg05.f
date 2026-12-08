      PROGRAM ALG0DR
C     Auto-generated bit-exact parity driver for ALG05 (Rusty Etch).
      INTEGER CMN_UD300C(2048)
      COMMON /UD300C/ CMN_UD300C
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_UD300C(IDX_K) = 0
  101 CONTINUE
      CMN_UD300C(1) = 2
      CMN_UD300C(2) = 3
      CMN_UD300C(3) = 4
      CMN_UD300C(4) = 1
      CMN_UD300C(5) = 2
      CMN_UD300C(6) = 3
      CMN_UD300C(7) = 4
      CMN_UD300C(8) = 1
      CMN_UD300C(9) = 2
      CMN_UD300C(10) = 3
      CMN_UD300C(11) = 4
      CMN_UD300C(12) = 1
      CMN_UD300C(13) = 2
      CMN_UD300C(14) = 3
      CMN_UD300C(15) = 4
      CMN_UD300C(16) = 1
      CALL ALG05
      WRITE (6, 900) 1
      DO 102 IDX_K = 1, 2048
         IF (CMN_UD300C(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD300C', IDX_K, CMN_UD300C(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         CMN_UD300C(IDX_K) = 0
  103 CONTINUE
      CMN_UD300C(1) = 1
      CMN_UD300C(2) = 2
      CMN_UD300C(3) = 3
      CMN_UD300C(4) = 4
      CMN_UD300C(5) = 1
      CMN_UD300C(6) = 2
      CMN_UD300C(7) = 3
      CMN_UD300C(8) = 4
      CMN_UD300C(9) = 1
      CMN_UD300C(10) = 2
      CMN_UD300C(11) = 3
      CMN_UD300C(12) = 4
      CMN_UD300C(13) = 1
      CMN_UD300C(14) = 2
      CMN_UD300C(15) = 3
      CMN_UD300C(16) = 4
      CALL ALG05
      WRITE (6, 900) 2
      DO 104 IDX_K = 1, 2048
         IF (CMN_UD300C(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD300C', IDX_K, CMN_UD300C(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         CMN_UD300C(IDX_K) = 0
  105 CONTINUE
      CMN_UD300C(1) = 4
      CMN_UD300C(2) = 1
      CMN_UD300C(3) = 2
      CMN_UD300C(4) = 3
      CMN_UD300C(5) = 4
      CMN_UD300C(6) = 1
      CMN_UD300C(7) = 2
      CMN_UD300C(8) = 3
      CMN_UD300C(9) = 4
      CMN_UD300C(10) = 1
      CMN_UD300C(11) = 2
      CMN_UD300C(12) = 3
      CMN_UD300C(13) = 4
      CMN_UD300C(14) = 1
      CMN_UD300C(15) = 2
      CMN_UD300C(16) = 3
      CALL ALG05
      WRITE (6, 900) 3
      DO 106 IDX_K = 1, 2048
         IF (CMN_UD300C(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD300C', IDX_K, CMN_UD300C(IDX_K)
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
